# GAP-25 第七刀 / GL-11j+GL-09（独立评审 + P1/P2 修复 + H2 夜间全量 + EBNF 全规则样本覆盖 + 基准真中位/来源）：评审发现循环覆盖泄漏、计数/中位/来源问题并修复

> 台账：`docs/l9.5/mainline-40-rounds-2026-12-20.md` R21；用户 2026-12-20 08:14「继续。每轮结束后自动下一轮。直接开40轮」；D90 已批（全部功能不后置）；D91（质量不降提速：R21 含 codegen P1 修复 → 全量门 + 完整 conformance；门中修复 AI 只读/待命）。
> 前置：R20 真实负载基准/入口块 alloca；R19 初始化 drop 标志；R13–R20 证据；独立评审 `docs/l9.5/independent-review-2026-12-20.md`（评审员只读审查 R1–R20）。
> 诊断码仍 **102**；内建名仍 **32** 行；无新诊断码/新内建。

## 1. 本轮定位

R21 = **独立评审 + 修复**（GAP-25 余项「独立评审」「H2 夜间全量」「parser 等价性」）+ 评审发现的 P1/P2 修复：
- 独立评审员（独立上下文只读）审 R1–R20，判定「部分可信（partly trustworthy）」，找出：R19 循环覆盖泄漏（P1）、逐二进制计数错误（P2）、10 run_ok/Vec 夸报（P2）、benchmark 上中位充中位（P2）、基准来源/口径偏松（P2）、`entry_alloca` 大槽常驻栈风险（P2）、moved/flag 路径不敏感（P2）。详见 `independent-review-2026-12-20.md` §2 表（逐项响应）。
- R21 修：R19 循环覆盖泄漏、alloca 4KB 上限、基准真中位/原始样本/来源/头注释；补：drop 次数/顺序断言、Vec 循环、混合路径保守行为测试、全规则样本 65/65、H2 夜间 30 例新种子基；更正 R13–R20 计数与 R20 中位。

## 2. P1 修复：R19 循环携带首次初始化「每轮覆盖」泄漏（`crates/l-mir/src/lower.rs`）

- **缺陷**：R19 `drop_old_for_assign` 对带 flag 根只在 `may_init[root]` 已真时才发 `emit_flag_guarded_drop`；循环体内**首次**赋值的降级点 `may_init` 仍为 false（循环后并集才可能置真）→ `for i in 0..3 { s = ... }` 每轮覆盖都不析构旧值，只在循环末 drop 最后一轮 → 泄漏 n-1 个值（String/Vec/Box）。R19 证据 MIR 亦显示循环体只有 `_1 = _8; _2 = const true`、循环末 `drop(_1)`；`init_flow.rs` 该程序只断言 exit 0 → 漏检。
- **修复（条件守卫）**：带 flag 整根目标在 **`may_init[root]` 为真，或目标声明在当前循环之外**（`root < loop_local_marks.last()` → 循环前几轮可能已把 flag 置 true）时发 `emit_flag_guarded_drop(root, flag)`；否则仍走 `emit_init_field_drops`（非循环首次赋值、循环体内新声明局部：此时 flag 必为 false，无需 dead guard）。整根 moved 仍保守跳过。**过程**：R21 首版做成「无条件守卫」，MIR 里首次赋值也留下永远走不到的旧值 drop 分支 → `array_init` 的 MIR drop 计数断言失败（`left: 2 right: 1`）→ 改为「`may_init` 或循环外声明」条件后 `array_init` 2/2、`init_flow` 5/5、`partial_init` 2/2、`real_bench` 4/4 及 20 个定向测试文件全过。
- **验证**（`init_flow.rs::loop_carried_init_overwrite_drops_previous_values`）：`for i in 0..3 { s = string_from("aa") }` MIR：`drop(_1)`==**2**（循环体覆盖前 + 作用域末）、`switch copy _2`==**2**；首个 `drop(_1)` 早于首个 `_1 = `（先析构后存新值）；for/while/条件覆盖/loop+break 运行 exit 0；while 覆盖型 MIR 同样 2 处 drop。修复前该 MIR 仅 1 处 drop（评审交叉验证）。
- **测试强度补强**：R19 正例补 `vec_loop_init`（`let mut v: Vec<i64>; for i in 0..3 { v = vec_new(); vec_push(v, i as i64) }`）→ 10 个 `run_ok` 名副其实；新增 drop-count/顺序断言（exit 0 不再被当作不泄漏证据）。

## 3. P2 修复：`entry_alloca` 大槽常驻栈 → 4KB 上限（`crates/l-codegen-llvm/src/emit.rs`）

- **风险**（评审 #6）：R20 把所有内联 alloca 提升到入口块；冷分支里的大字面量（如 `[0i64; 10_000_000]`）会在函数入口就占掉整个栈（旧代码只在分支执行时才分配）。R20 回归测试 prologue 断言偏弱（OR `>=5`），只覆盖 format+数组字面量。
- **修复**：`const ENTRY_ALLOCA_MAX: u64 = 4096;`；`entry_alloca(decl, size)`：`size <= 4096` → 入口块（循环复用）；`size > 4096` → **执行点内联 alloca**（旧行为）。10 个调用点全部传实际字节数：format/print 槽 24B、`Rvalue::Repeat`（零/非零）`layout_of(ty).size`、assert `sa`/`sb` `elem.size*n`、kprint 64B、`StrToOwned` 结果槽 `layout.size`、`&str` 胖指针槽 `layout_of(ty).size`、Aggregate 胖指针 16B、Aggregate 一般槽 `extent.size`。
- **不变量文档**：入口槽指针**不得逃逸**到语句外（当前 MIR 的 Aggregate/Repeat/format/StrToOwned/&str 结果都被立即 load/store 到目标；递归每次调用各自分配；`-g` 的 `!dbg` 仍只挂 body）。>4KB 大槽在循环内仍可能累积栈（旧行为；P-78 记录）。
- **验证**（`real_bench.rs::alloca_hoist_cap_keeps_large_slots_out_of_entry_block`）：`[i64; 64]`（512B）字面量槽 → 入口块 2 个（局部+字面量）、`bb0:` 后 0 个；`[i64; 1000]`（8KB）→ 入口块 1 个（局部）、`bb0:` 后 1 个内联；2 万轮循环 + 冷分支 `-O0`/`-O2` 均 exit 0。R20 回归 `loop_inline_allocas_are_hoisted_to_entry_block` 收紧 prologue 断言（format 槽与 `[4 x i64]` 槽都须在入口块）。「11 处」更正为 **10 个调用点（format/print 共用；9 类槽）**。
- **新发现（P-78）**：多 MB 常量数组字面量（`[i64; 600000]` = 4.8MB）在 `clang -O0` 下触发 LLVM 崩溃（`PLEASE submit a bug report`），与 alloca 提升无关；`[i64; 64]`/`[i64; 1000]` 正常；属 LLVM/常量聚合 store 限制，记 P-78（避免在 -O0 用多 MB 常量数组字面量；`[i64; 2000000]` 也会因局部槽 16MB 栈帧失败）。

## 4. 独立评审 + 混合路径保守行为（评审 #7）

- 实测（R21）：`if c { drop(s) } else { s = new }`（已初始化与带 flag 未初始化声明）→ 保守 **`E-DOUBLE-DROP`**（`move_check` 并集 may-moved 与作用域末 flag 守卫冲突）；`if c { drop(s) }`（无重赋值）→ 接受，但未 drop 路径按静态 `moved` 整根保守跳过（可能泄漏）。原因：`lower_if` 不快照 `moved`、`move_check` join 并集、`mark_place_moved` 不清 flag。
- R21：新增 `init_flow.rs::mixed_conditional_drop_and_reinit_are_conservatively_handled` 锁定三形态（两个 `E-DOUBLE-DROP` 负例 + 一个 `run_ok`），P-76/证据/边界明示；**修复延后 R22 首候选**（flag-aware move_check / 路径敏感 moved：flag 承载 alive、移动/drop 清 flag、守卫分支识别）。
- 评审 #3 计数：R21 用 `#[test]` 实际计数校正 R13–R20 证据/台账/§21/HANDOFF/交接/manifest 中逐二进制计数（`replace_drop` 2、`replace_swap` 2、`array_init` 2、`hashmap` 4、`enum_drop` 3、`user_copy` 3、`user_range` 2、`user_rw_checked` 2、`cap_lifecycle` 3、`user_ptr` 3；其余核对正确）；**规则**：逐二进制计数为人工摘录，总数以官方门为准；自动生成脚本列 R22。

## 5. 真实负载基准更正（评审 #4/#5）

- **真中位**：`scripts/real-bench.ps1` 改真中位（偶数取两中值平均）+ `median_definition`；重测（2026-12-20 R21 树）：速度比 `sort_heap 0.98`、`hashmap_kv 0.72`、`bytes_parse 0.78`、`text_build 0.96`、`matmul 0.67`、`alloc_churn 0.62` → **真中位 0.75**（R20 旧值 0.88 为上中位，评审更正）。Man/C ms：76.26/74.54、47.47/34.14、20.38/15.97、64.29/61.84、24.15/16.11、29.69/18.34；校验和逐位一致（655818401/356590083/8803574/234289587/92562621/929882661）。
- **来源/样本**：报告新增 `lanc_version`/`clang_version`/`git_head`/`man_samples_ms`/`c_samples_ms`/`median_definition`/`note`（语义等价实现 + 内存策略披露：C 预分配缓冲/数组，Man Vec/String 增长，哈希表内部实现不同，alloc_churn 按 Man 倍增 realloc；Man `-O2` 默认溢出检查开、C 未开；单机 1 预热+5 次取最小、不设门限）。
- **口径更正**：措辞由「同算法/同数据」改「**同逻辑/同数据/同确定性校验和（语义等价实现）**」；修正 Man 头注释旧规模（sort 600000、hashmap 32万/64万、bytes 80万~3.2MB、text 40万、matmul 224/11.2M、alloc 12万/6万）；R20 证据/§21/HANDOFF/交接/manifest/P-77/台账更正 median=0.75 并注明 R21 评审更正。
- **测试**（`real_bench.rs::real_workload_catalog_and_report_contract` 增强）：解析每行 `speed_c_over_man` 计算真中位并与报告 `median_c_over_man` 比对（±0.002）；逐行 `checksum_match: true`、速度>0；`median_definition`、`man_samples_ms`/`c_samples_ms` 存在；`all_checksum_match: true`。
- **未做**：自动重建 release 编译器（仍 `target\debug\lanc.exe`；报告记录路径+`--version`+git head）；更大/多机/大应用负载 → R22+。

## 6. H2 夜间全量随机重跑（GAP-25 余项）

- `powershell -NoProfile -ExecutionPolicy Bypass -File scripts\fuzz-long.ps1 -H2SeedBase 2026122001`（完整夜间配置：Frontend 50000 / Hir 20000 / Mir 10000 / H1 2000 / **H2 30**；新种子基 2026122001）：
  - lex/parse + resolve/check + lower/verify smoke：**50000 + 20000 + 10000 全过**；
  - H1 结构化语法 fuzz：**2000 例全过**（316.68s；2 测试）；
  - **H2 差分（Man -O0/-O2 vs clang -O0/-O2；30 例，种子基 2026122001）：30 例全过**（316.63s；`fuzz_h2_differential_long`+`smoke`）；退出码 0；
  - 总耗时 **642.3s**；`docs/l9.5/h2-nightly-2026-12-20.json` 记录配置/种子/时长/结果；日志留本机临时（`%TEMP%\man-r21-h2-nightly.log`，不入库）。
- **未做**：H3 压测复跑（1 万函数/10 万行等；`stress-h3.ps1`）、H2 多批连续夜间（每晚 30 例）→ 后续；H2 生成器覆盖语言子集（纯整数/分支/循环；不含字符串/向量/借用）仍限。

## 7. Parser 等价性：EBNF **全规则样本覆盖**（65/65）

- `docs/spec/grammar-samples.json`：**38 → 77 样本**（71 accept / 6 reject），新增 39 条覆盖此前无样本的 EBNF 非终结符：CompilationUnit、FieldDecl、VariantDecl、MethodSig、ImplMethod、ExternFn、TypeParams、ParamList、ExternParamList、Param、Receiver、Attr、AttrName、AttrArg、AttrValue、TupleType、TailExpr、AssignStmt、ExprStmt、IfStmt、WhileStmt、LoopStmt、BreakStmt、ContinueStmt、ReturnStmt、Unary、Postfix、Primary、ClosureParam、Arm、AsmItem、BinOp、Bind、Block、Cast、Expr、LetPat、MatchPat、Type。
- 新契约测试 `crates/l-frontend/tests/grammar_contract.rs::grammar_rules_are_all_covered_by_samples`：每条 EBNF 规则（65）至少被 1 个样本引用；样本不得引用文法外规则；`samples.len() >= rules.len()`；输出 `GRAMMAR_RULE_COVERAGE rules=65 samples=77 covered=65`。
- 实测：grammar_contract **5/5 过**（`GRAMMAR_CONTRACT rules=65 refs=71 keywords=27 quoted=223`、`GRAMMAR_DECISIONS decisions=12 precedence_levels=11`、`GRAMMAR_RULE_COVERAGE rules=65 samples=77 covered=65`、`GRAMMAR_SAMPLES total=77 accept=71 reject=6`、`GRAMMAR_DOC_SYNC bytes=4976 markers=2`）。
- **仍是样本级合同**（每规则 ≥1 例的接受/拒绝；非形式化完整等价性证明：未穷举/未证明 parser 接受集 == 文法语言）；「parser 完整等价性」在 GAP-25 仍列余项，但样本覆盖从「关键产生式 26」推进到「全规则 65/65 + 77 例」。

## 8. 测试、precheck、门、P-51、提交（回填）

- 测试数：R20 1648 + `grammar_contract` +1（65/65 覆盖）+ `init_flow` +2（循环覆盖 drop 计数、混合路径保守）+ `real_bench` +1（alloca 4KB 上限） = **1652 预期**；诊断码 **102**。
- **precheck 1（2026-12-20 20:47:13–20:48:04；开跑 HEAD `d144c64`（Lead 复核 R20 中位，登记待修；R20 收口；D91 门中只读/待命）+R21）**：musl 0、crates 0、`--bin lanc` 68、lanc 101（**`array_init::array_elements_partial_init_and_element_moves` 失败：`left: 2 right: 1`**）、clippy 0、fmt 0；44 行 / 405 passed / 1 failed（失败后该批后续用例未跑全）。**原因**：R21 首版对带 flag 根**无条件**发旧值守卫 → 非循环首次赋值/数组整根覆盖也留一个永远走不到的旧值 `drop` 分支，MIR drop 计数断言失败（`drop(_1)` 2 次 vs 1 次）。**修**：守卫条件改为「`may_init[root]` 真 **或** 目标声明在当前循环之外（`root < loop_local_marks.last()`，循环前几轮可能已置 flag）」；非循环首次赋值仍走静态字段析构 → `array_init` 2/2 恢复。**precheck 2（2026-12-20 20:52:36–20:58:39，≈363s；同 HEAD `d144c64` + R21）**：musl 0、crates 0、`--bin lanc` 68、lanc 0、clippy 0、fmt 0 → **72 行 / 947 passed / 0 failed / 1 ignored**（`lanc` 定向：`checks` 383/1 ignored、`init_flow` 5、`real_bench` 4、`array_init` 2、`partial_init` 2、`replace_drop` 2、`replace_swap` 2、`field_moves` 3、`for_borrow` 2、`hashmap` 4、`user_ptr` 3、`user_addr_limit_32` 3、`box_heap` 5、`box_field_move` 2、`enum_drop` 3、`foreach_ownership` 3、`cli` 64、`test_cmd` 26 等；未含 `conformance` 15 与 `const_static_repair` 1 → 行/数比 R20 precheck 少 2/16）。
- **官方门尝试 1 通过（2026-12-20 20:58:40–21:13:24，≈884s；开跑 HEAD `d144c64`（Lead 复核 R20 中位；R20 收口；树含 R21 未提交改动；D91 门中修复 AI 只读/待命 → 窗内无提交）**：**exit 0 / 1652 passed / 0 failed / 6 ignored / 139 行 / 884s / `QUALITY GATE PASSED` / 门后孤儿 0**；fmt 0、clippy 0、Linux musl 过；QEMU boot smoke + H1 fuzz；`checks` 383/1 ignored、`cli` 64、`bin` 68、`dap` 107、`lsp` 8、`fmt` 7、`test_cmd` 26、`conformance` 15（完整）、**`init_flow` 5**、**`real_bench` 4**、`grammar_contract` 5（l-frontend）、`partial_init` 2、`replace_drop` 2、`replace_swap` 2、`field_moves` 3、`array_init` 2、`for_borrow` 2、`foreach_ownership` 3、`box_field_move` 2、`box_heap` 5、`user_ptr` 3、`user_addr_limit_32` 3、`hashmap` 4、`audit_cap` 2、`cap_lifecycle` 3 等。**P-51**：窗内无提交（修复 AI 窗口 423–462 已收尾待命；Lead `d144c64` 在 R21 开始前已提交）→ 无需 P-51 复跑（门即稳定树；R21 改动全在门快照工作树内）→ **最终 1652 = 门 1652 + 0**（R20 1648 + `init_flow` +2 + `real_bench` +1 + `grammar_contract` +1）。**D91 实测**：precheck 2 次（第 1 次 `array_init` 失败：首版无条件守卫）＋门 1 次；无门重试/无并发 flake；门 884s（较 R20 955.7s 短）；一次通过。
- **P-51**：窗内无提交 → 无需 P-51 复跑（门即稳定树；R21 改动在门快照工作树内）；见上。
- 最终：**1652 = 门 1652 + 0**；**CI**：R20 `458b63f` ci success + release success；Lead `d144c64` ci success；修复 AI 423–462 已收尾；**R21 推送后 pending（R22 回填）**；**提交**：**`d90ac6a`**（39 文件 +1356/−171：`lower.rs`、`emit.rs`、`init_flow.rs`、`real_bench.rs`、`grammar_contract.rs`、`grammar-samples.json`（38→77）、`bench/real/*`、`scripts/real-bench.ps1`、`real-bench-report.json`、独立评审/R21 证据/H2 JSON、P-77 勘误/P-78、21 §310 勘误/§311、17/22/三环、待修条目删除、R13–R20 证据计数勘误 21 文件）+ 状态提交（HANDOFF/交接/manifest/台账/hash/CI 回填）；**门后孤儿 0**。

## 9. 边界（如实）与后续

- **独立评审是单评审员只读审查**（1 个独立上下文；未跑 cargo；抽查 R13–R20 为主）；评审发现均已响应（修复或显式锁定+文档化），但**不构成审计级/形式化保证**。
- **Linux 宿主原生全量**仍缺：本机无 WSL（`wsl -l` 无发行版）、无 Docker；OQ-U-01 测试驱动是 Windows oracle；CI ubuntu job 仅 build+CLI/install smoke（非全量）→ 仍为 GAP-25 余项（R22+ 评估 Linux 测试驱动移植；本轮未做）。
- **parser 完整等价性**：仅样本级 65/65 覆盖（77 例）；未做穷举/双向形式化证明。
- **混合路径**（条件 drop + 另路径重初始化）仍保守 `E-DOUBLE-DROP` / 条件 drop-only 可能泄漏；修复 R22 首候选（flag-aware move_check/路径敏感 moved）。
- **`entry_alloca`**：>4KB 大槽保持内联（循环内大槽仍可能累积栈）；多 MB 常量数组字面量 -O0 触发 LLVM 崩溃（P-78）；全部 9 类槽的循环覆盖测试可再加。
- **conformance-report.json**：R21 未重生成（仍 R19 期 `generated_at 2026-12-20T13:59:50` / commit `5b85d68`；未含 R20/R21 新测试与 grammar 5 测试/77 样本）→ R22 重生成；`real_bench`/`grammar_contract` 计数以官方门为准。
- **H2 夜间**：单批 30 例（种子基 2026122001）+ H1 2000 + smoke 80k；非连续多晚；H2 子集不含字符串/向量/借用。
- **基准**：6 个小负载（20–76ms/项）、单机、`target\debug\lanc.exe`、无多机/统计显著性/RSS；未用 release 编译器；真中位 0.75（0.62–0.98× C；同量级，不宣称全面超越）。
- 仍缺（D90 全部 1.0 必做）：GAP-03（字段级运行时 drop 标志、FnMut/FnOnce、动态下标元素移出/部分 move、`*r` 引用 T/更广自别名、自定义迭代器/`while let`、经 `&mut` 引用写非 Copy 字段、元组源语法、OQ-U-07/08/09、线程/锁/SMP/litmus、混合路径）；GAP-07（`validate`/EFAULT、页表/CR3、TOCTOU、DMA、`cap_revoke_all(domain)`、32 位 `String`/`Vec`/`HashMap`/含胖字段聚合、32 位低地址用户内存）；GAP-25 余项（Linux 宿主全量、H3/连续夜间、parser 形式等价、更大的真实负载/多机/RSS、自动证据计数脚本、release 编译器基准）；GL-11c 剩余；GL-04b、GL-11a/b/d/f–k、GL-08/09/10、手册/dogfood/契约、COMMON-01。
- **GAP-25 仍 🟡；Gate-L 未过、无发布**；诊断码 **102**；测试数以官方门为准。
