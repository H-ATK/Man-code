# B21-R2（B21 第二轮；GAP-25 / GL-11j 批 246）——**正则表达式与通配符匹配 4 O 级**（9 形状：T1、T2、T3、T4、T5、T6、T7、T8、T9）；`miscompile_probes` 263/263；tests 2189；B21 2/40——2026-12-29

> **状态（B21-R2，2026-12-29）**：**B21 第二轮**（Lead D453 派 DSH subagent `b21-mainline` 接 B20 40/40；唯一 core writer）；**B20 40/40 收口 `c933bed3`（D452；clean 0/40；tests 2187；miscompile 261/261）**；**CI：B21 in_progress/queued R1；B20 success 36 轮（R1–R36）；in_progress/queued R37–R39；R40 skip（终稿）；**clean 仍 0/40（全量门未跑）**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 246：正则表达式与通配符匹配）
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b21r2/`**（9 `.man` + README）；新测试 `miscompile_probes::b21_r2_regex_wildcard_matching_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_wildcard_star_dp | 通配 '*' DP：a*b 对 aaab → 匹配 → 10+4=14 | **14** |
  | T2_single_char_question | 单字符 '?'：a?c 对 abc→匹配、ac→长度不符 → 1*10+3=13 | **13** |
  | T3_char_class | 字符类 [abc]d 对 ad、bd、ed → 命中 2/3 → 2*100+3=203 | **203** |
  | T4_dot_star_regex | 正则 '.'/'*'：a.*c 对 abbbc→1、abbb→0 → 1*10+5=15 | **15** |
  | T5_anchors_start_end | 锚点 ^/$：^ab 对 abc、ab$ 对 cab → 2 命中 → 2*10+3=23 | **23** |
  | T6_case_insensitive | 大小写忽略 he*lo 对 HELLO→1、hello!→0 → 1*10+0*100+2=12 | **12** |
  | T7_multi_pattern_count | 多模式计数 a?c、*b*、x × abc、xbc → 3 命中 → 3*10+2=32 | **32** |
  | T8_escaped_literal | 转义字面 \*：a\*b 对 a*b→1、aab→0、aaab→0 → 1*10+3=13 | **13** |
  | T9_substring_wildcard | 子串通配 b*c 在 abbc 的起点 → i=1、2 命中 → 2*10+4=24 | **24** |
- **可用**：通配 '*' DP（匹配任意序列）；'?' 单字符；字符类 [abc] 扫描；LeetCode 式 '.'+'*' 递归（零次/一次继续）；^/$ 锚点（startsWith/endsWith）；大小写折叠（ASCII 大写→小写）；多模式×多文本计数；反斜杠转义字面量；子串起点通配计数
- **注意**：字符为 ASCII 整数码；模式/文本长度 ≤6；未测 UTF-8/非 ASCII/字符类范围 [a-z]/取反 [^a]/分组/或/花括号量词；未测回溯爆炸/长文本性能；输入写死
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b21_r2` → 1 passed（262 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2193/6/2187/2189。
- **矩阵**：JSON `summary.r317` + MD `批 246`；**行数 129 不变**；**`miscompile_probes` **263/263**（262→263）**（新测试 1 passed；`--list` 计数 263）；tests 2188→**2189**；evidence OK（**131/2193/6/2187/2189**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 08:03`（Asia/Shanghai）。
- **CI**：B21 in_progress/queued R1。
- **B20 CI**：B20 success 36 轮（R1–R36）；in_progress/queued R37–R39；R40 skip（终稿）。
- **B19 CI**：success 39 轮（R1–R39）；R40 skip；**B18 CI**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17 CI**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/40、B19 0/40、B20 0/40、B21 0/{r}；不称 clean。
- **并行 Lead**：唯一 core writer `b21-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17/B18/B19/B20 终稿历史。

## 3. 未做 / 边界
- **CI 记录**：B21 in_progress/queued R1；R1 起 push 前 `cargo fmt --check` 0；**B21 0/2 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B21 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 246 边界：字符为 ASCII 整数码；模式/文本长度 ≤6；未测 UTF-8/非 ASCII/字符类范围 [a-z]/取反 [^a]/分组/或/花括号量词；未测回溯爆炸/长文本性能；输入写死
- 全量门未跑 → **B21 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b21_r2_regex_wildcard_matching_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b21r2/`（9 `.man` + README）、矩阵（r317/批 246）、B21 台账、报告、P-614、21 §849、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B21-R3+）**：GL-11j/GAP-25 批 247+；跟踪 B21 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B21 40/40 后停手报 Lead（不自行开 B22）**。
