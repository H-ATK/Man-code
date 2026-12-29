# B21-R4（B21 第四轮；GAP-25 / GL-11j 批 248）——**霍夫曼编码 4 O 级**（9 形状：T1、T2、T3、T4、T5、T6、T7、T8、T9）；`miscompile_probes` 265/265；tests 2191；B21 4/40——2026-12-29

> **状态（B21-R4，2026-12-29）**：**B21 第四轮**（Lead D453 派 DSH subagent `b21-mainline` 接 B20 40/40；唯一 core writer）；**B20 40/40 收口 `c933bed3`（D452；clean 0/40；tests 2187；miscompile 261/261）**；**CI：B21 in_progress/queued R1–R3；B20 success 38 轮（R1–R36、R38–R39）；in_progress/queued R37；R40 skip（终稿）；**clean 仍 0/40（全量门未跑）**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 248：霍夫曼编码）
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b21r4/`**（9 `.man` + README）；新测试 `miscompile_probes::b21_r4_huffman_coding_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_char_frequencies | 频次统计 abracadabra：distinct 5、总 11 → 5*10+11=61 | **61** |
  | T2_merge_cost | 合并代价：权重 [2,3,5,7,9] → 5+10+16+26=57 | **57** |
  | T3_weighted_path_length | WPL=Σw·l：w=[5,2,7,3,9]、l=[2,3,3,4,4] → 10+6+21+12+36=85 | **85** |
  | T4_code_length_sum | 定制前缀码位长：a=0、b=10、r=110、c=1110、d=1111 → abracadabra 共 23 位 | **23** |
  | T5_decode_prefix_bits | 前缀码位流解码：0|10|110|0|1110|0|1111|0|10|110|0 → 11 符号、校验 1 → 11*10+1=111 | **111** |
  | T6_bit_savings | 压缩节省：11 字符×8 位=88、编码 23 位 → 88−23=65 | **65** |
  | T7_equal_weight_merge | 等权合并：4 个 4 → 代价 32；5 个 1 → 代价 12 → 32*10+12=332 → 332%256=76 | **76** |
  | T8_min_heap_ops | 最小堆 push 5,2,7,3,9 → pop 2、3 → push 1 → pop 1、5 → 2315%256=11 | **11** |
  | T9_fixed_code_decode | 定长 2 位码解码 hello（h=00,e=01,l=10,o=11）→ 104+101+108+108+111=532 → 532%256=20 | **20** |
- **可用**：String 逐字符频次表（128 槽）；有序表两次取最小合并（合并代价）；WPL=Σw·l；变长前缀码（0/10/110/1110/1111）位长累加；位流按前缀解码计数校验；原 8 位/字符 vs 编码位数的节省；等权合并 tie；最小堆 push（上浮）/pop（下沉）用 `&mut [i64]` + 游标数组；定长 2 位码解码字符和
- **注意**：小规模（权重 ≤5 项、文本 ≤11 字符）；整数权重；未测真实建树/码表生成；未测 32 位位流/大文本；未测负权/零权；未测浮点熵；未测多符号编码；输入写死
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b21_r4` → 1 passed（264 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2195/6/2189/2191。
- **矩阵**：JSON `summary.r319` + MD `批 248`；**行数 129 不变**；**`miscompile_probes` **265/265**（264→265）**（新测试 1 passed；`--list` 计数 265）；tests 2190→**2191**；evidence OK（**131/2195/6/2189/2191**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 08:08`（Asia/Shanghai）。
- **CI**：B21 in_progress/queued R1–R3。
- **B20 CI**：B20 success 38 轮（R1–R36、R38–R39）；in_progress/queued R37；R40 skip（终稿）。
- **B19 CI**：success 39 轮（R1–R39）；R40 skip；**B18 CI**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17 CI**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/40、B19 0/40、B20 0/40、B21 0/{r}；不称 clean。
- **并行 Lead**：唯一 core writer `b21-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17/B18/B19/B20 终稿历史。

## 3. 未做 / 边界
- **CI 记录**：B21 in_progress/queued R1–R3；R1 起 push 前 `cargo fmt --check` 0；**B21 0/4 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B21 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 248 边界：小规模（权重 ≤5 项、文本 ≤11 字符）；整数权重；未测真实建树/码表生成；未测 32 位位流/大文本；未测负权/零权；未测浮点熵；未测多符号编码；输入写死
- 全量门未跑 → **B21 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b21_r4_huffman_coding_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b21r4/`（9 `.man` + README）、矩阵（r319/批 248）、B21 台账、报告、P-616、21 §851、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B21-R5+）**：GL-11j/GAP-25 批 249+；跟踪 B21 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B21 40/40 后停手报 Lead（不自行开 B22）**。
