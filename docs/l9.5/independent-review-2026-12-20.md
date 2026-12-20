# 独立评审报告：主线新一批 R1–R20（2026-12-20，独立评审员 + 主线响应）

> 评审对象：新一批 40 轮 R1–R20（HEAD `458b63f`；R20 收口）证据/代码/测试。评审员为**独立上下文**的只读审查
> （不跑 cargo/QEMU/lanc、不写文件；只读 `git log/show/diff`、源码、证据、测试）。评审员结论与主线响应原样保留；
> 主线在 R21 逐项修复/记录。评审员原始清单由 R21 主线转录（`independent-reviewer` subagent，2026-12-20）。
> 关联：`docs/l9.5/gap-25-r21-independent-review-nightly-2026-12-20.md`（R21 修复证据）、台账 R21。

## 1. 评审员结论（原文）

R1–R20 artifacts are **partly trustworthy**: the R13–R20 feature commits, new test files, diff scope, diagnostic count (102, verified from `codes::ALL`), and Gate-L/no-release boundaries line up, and the R20 `entry_alloca` fix looks structurally sound for the current MIR. They are **not yet audit-grade evidence**: I found a real memory-leak defect in R19's headline loop-carried drop-flag feature, a systematic set of wrong per-binary test counts in R13–R20 evidence/ledger/HANDOFF/manifest/§21, an unsupported "10 run_ok / Vec loop" claim, and a mislabeled benchmark "median". No silent double-free or wrong-value bug was found in the sampled paths; the Gate-L status itself is stated honestly throughout.

## 2. 评审发现与主线响应（R21）

| # | 严重度 | 发现（摘要） | 主线响应（R21） |
|---|---|---|---|
| 1 | **P1** | **R19 循环携带首次初始化的覆盖泄漏**：`drop_old_for_assign` 只在 `may_init[root]` 已真时才发 flag 守卫；循环体内首次赋值降级时 `may_init` 仍 false → `for i in 0..3 { s = ... }` 每轮覆盖不析构旧值（只 drop 最后一轮；R19 证据自己的 MIR 也显示循环体只有 `_1 = _8; _2 = const true`、仅循环末 `drop(_1)`）→ 与「每轮覆盖先按 flag 析构」声明矛盾；`init_flow.rs` 该程序只断言 exit 0 | **已修**（R21 `lower.rs`）：带 flag 的整根目标**无条件**发 `emit_flag_guarded_drop`（false 分支=静态字段析构，对从未整体初始化的路径安全）；新增 `loop_carried_init_overwrite_drops_previous_values`：MIR `drop(_1)`==2、`switch copy _2`==2、首个 drop 早于首个赋值；for/while/条件覆盖/loop+break 运行 exit 0；新增 Vec 循环 `run_ok`（10 个 `run_ok` 名副其实）。证据/P-76/R19 证据勘误。 |
| 2 | **P2** | R19 测试/证据夸大：称「10 个 run_ok…Vec 循环」实为 9 且无 Vec；exit 0 不能证明不泄漏；MIR 只 `contains("switch copy _2")`/`contains("drop(_1)")` 不校验位置/次数 → 泄漏逃逸 | **已修**：补齐 Vec 循环（10 个）；新增 drop 次数/顺序断言（见 #1）；`loop_carried_init_overwrite_drops_previous_values` 显式锁 MIR 结构。 |
| 3 | **P2** | 逐二进制测试计数在 R13–R20 证据/台账/HANDOFF/manifest/§21 系统性写错：`replace_drop` 2（实 2）、`replace_swap` 2（实 2）、`array_init` 2（实 2）、`hashmap` 4（实 4）、`enum_drop` 3（实 3）、`user_copy` 3（实 3）、`user_range` 2（实 2）、`user_rw_checked` 2（实 2）、`cap_lifecycle` 3（实 3）、`user_ptr` 3（实 3）；总数 1648/1645/1644/1642/1640 一致、新文件计数正确 | **已修**：用 `#[test]` 实际计数校正 R13–R20 证据/台账/§21/HANDOFF/交接/manifest/P-76/P-77 中所有列出的逐二进制计数；新增 R21 说明「逐二进制计数以 `cargo test -- --list`/实测为准，证据里的回归清单为人工摘录，总数以官方门为准」；建议后续脚本自动生成（R22+）。 |
| 4 | **P2** | R20「中位 C/Man = 0.88」是**上中位**（6 项取第 4 个；0.635/0.651/0.688/0.884/0.978/1.053 的真中位 = (0.688+0.884)/2 = 0.786）；`real_bench.rs` 只断言 key 存在 | **已修**：`scripts/real-bench.ps1` 改**真中位**（偶数取两中值平均）并写 `median_definition`；报告重生成：速度比 0.98/0.72/0.78/0.96/0.67/0.62 → **真中位 0.75**（R21 重测）；`real_bench.rs` 解析报告数值校验真中位（±0.002）、逐行 `checksum_match: true`、速度>0、原始样本键存在；R20 证据/§21/HANDOFF/交接/manifest/P-77/台账更正为 0.75 并注明「R21 评审更正：旧 0.88 为上中位」。 |
| 5 | **P2** | 基准「同算法」与来源偏松：C 多预分配（`text_build` 32MB、`bytes_parse` 8MB、`sort_heap`/`matmul` 数组）、Man 用 Vec/String 增长；Man 头注释仍写预调规模（sort 400000、hashmap 16万/32万…）；报告 `lanc` 为 `target\debug`；无 clang 版本/原始样本 | **已修**：措辞改「同逻辑/同数据/同确定性校验和（语义等价实现）」并逐项披露内存策略（C 预分配 vs Man 增长；哈希表内部实现不同；alloc_churn 按 Man 倍增 realloc）；修正 6 个 Man 头注释规模；报告新增 `lanc_version`/`clang_version`/`git_head`/`man_samples_ms`/`c_samples_ms`/`median_definition`/新 `note`。**未做**：自动重建 release 编译器（仍用 target\debug 构建的 lanc；报告记录路径与版本）→ 记 R22 候选。 |
| 6 | **P2** | `entry_alloca` 提升今日 MIR 下安全（值均立即 load/store、递归各自分配、`-g` 不受影响），但**大槽常驻栈**风险：冷分支大字面量 `[0u8; 10M]` 现在入口就占栈；「指针不逃逸」不变量未写明；回归测试只覆盖 format+数组字面量（10 个调用点/9 类槽）；prologue 断言偏弱（OR `>=5`） | **已修**：`entry_alloca` 加 **4KB 上限**（`ENTRY_ALLOCA_MAX=4096`）：≤4KB 提升入口块复用，>4KB 保持执行点内联（旧行为）；`FnCtx` 文档写明入口槽指针不得逃逸；新增 `alloca_hoist_cap_keeps_large_slots_out_of_entry_block`（IR：512B `[i64; 64]` 入口 2 个/bb0 后 0 个；8KB `[i64; 1000]` 入口 1 个局部/bb0 后 1 个内联；-O0/-O2 运行 exit 0）；R20 回归测试 prologue 断言收紧（要求 format 槽与 `[4 x i64]` 槽都在入口块）；「11 处」更正为 **10 个 `entry_alloca` 调用点（format/print 共用 1；9 类槽）**。**边界**：>4KB 大槽在循环内仍可能累积栈（旧行为；P-77/P-78 记录）；**新发现**：多 MB 常量数组字面量在 `clang -O0` 下会崩（LLVM bug，与提升无关；`[i64; 600000]` 复现）→ 记 P-78。 |
| 7 | **P2** | R19 静态 `moved`/flag 交互是路径不敏感：`lower_if` 不快照 `moved`；`move_check` join 取并集；`mark_place_moved` 不清 flag。`if c { drop(s) } else { s = new }` 很可能误报 `E-DOUBLE-DROP`；仅 `if c { drop(s) }` 在 else 路径可能泄漏；两种都未测试 | **部分处理（R21）**：实测确认 `if c { drop(s) } else { s = new }`（已初始化与带 flag 未初始化声明两种）→ 保守 **`E-DOUBLE-DROP`**；`if c { drop(s) }`（无重赋值）→ 接受、未 drop 路径按静态 moved 整根跳过（可能泄漏）；新增 `mixed_conditional_drop_and_reinit_are_conservatively_handled` 锁定三形态并在 P-76/证据/边界写明；**修复延后 R22**（需 flag-aware move_check 或路径敏感 moved：drop 标志承载 alive 状态/清除 moved/move_check 识别 flag 守卫分支）→ 列为 R22 首候选。 |
| 8 | confirmed | 多处核对一致：R16/R17/R18/R20 提交与证据、R13/R14 helper 实现与测试、R18/R20 边界文档、Gate-L/GAP 状态与「无发布」一致；C 基线在 CI 可用（ci.yml 装 LLVM + `MAN_LLVM`） | 保持；R21 不改变该结论。 |

## 3. 评审员抽查范围（原文）

Read: `docs/l9.5/mainline-40-rounds-2026-12-20.md`, `status/manifest.json`, `HANDOFF.md`, §21 §306–§310, `KNOWN_PITFALLS.md` P-76/P-77, R13–R20 `gap-*` evidence; tests `real_bench.rs`, `init_flow.rs`, `box_field_move.rs`, `for_borrow.rs`, `user_addr_limit_32.rs`, `user_overlap_addr.rs`, `user_bytes_checked.rs` (skim), `crates/l-frontend/tests/grammar_contract.rs`; all `bench/real/*` sources + `workloads.json`; `scripts/real-bench.ps1`, `scripts/check.ps1`, `.github/workflows/ci.yml`, `Cargo.toml`; `emit.rs` R13/R14/R16/R19/R20 hunks, `lower.rs` R19 area, `move_check.rs`. Commands: `git log/show/--stat/diff`, `git status`, `Select-String` counts of `#[test]`/`#[ignore]`/`ALL`. 评审时工作树有 R21 WIP（`grammar_contract.rs`、`grammar-samples.json`），HEAD 仍 `458b63f`。

## 4. 评审员建议 → R21/R22 处理

1. **修 R19 循环覆盖泄漏 + drop 计数/插桩测试** → R21 已修（#1/#2）。
2. **自动化证据计数** → R21 手工校正 + 规则写入 P-78；自动生成脚本列 R22。
3. **修基准真中位/测试/基线描述/原始样本/来源** → R21 已修（#4/#5）。
4. **`entry_alloca` 栈策略 + 冷分支大字面量/递归/全部槽类测试 + 指针逃逸不变量** → R21 已加 4KB 上限 + 测试/文档；全部 9 类槽的循环覆盖测试可再加（R22）；冷分支多 MB 字面量遇到 LLVM -O0 崩溃（P-78）。
5. **路径敏感 moved / flag-aware move_check 测试** → R21 已锁定保守行为并文档化（#7）；修复 R22 首候选。
6. **GAP-25 证据做实：真跑 H2 夜间并发布日志；更大/多机真实负载；保留独立评审** → R21 已完成独立评审 + H2 夜间全量（30 例新种子基，`docs/l9.5/gap-25-r21-independent-review-nightly-2026-12-20.md`）；更大/多机负载留 R22+。

## 5. 结论

评审员判定「部分可信（partly trustworthy）」；R21 已修 P1 泄漏与主要 P2（计数/中位/来源/大槽风险/测试强度），并显式锁定/文档化剩余保守行为与边界；**未发现静默双 free/错值**。剩余 P2（#7 修复、#5 自动重建 release 编译器、#6 全槽类覆盖、#3 自动计数）进 R22；**Gate-L 未过、无发布** 结论不变。
