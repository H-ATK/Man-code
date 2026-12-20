# GAP-25 第六刀 / GL-11j+GL-09（GAP-13 真实负载基准）：6 个真实负载 Man vs C 对照 + P0 修复：循环内联 alloca 栈泄漏（format/print/kprint/数组/聚合/切片/StrToOwned → 入口块 alloca）

> 台账：`docs/l9.5/mainline-40-rounds-2026-12-20.md` R20；用户 2026-12-20 08:14「继续。每轮结束后自动下一轮。直接开40轮」；D90 已批（全部功能不后置）；D91（质量不降提速：本轮含 codegen 修复 → 全量门 + 完整 conformance；门中修复 AI 只读/待命）。
> 前置：GAP-25 R3/R11（H2 差分/五档/随机种子）、GAP-13（真实负载基准要求，`01 §4.3` / D73–D75）；既有 `bench/` 为**微基准**（20 个小内核），本轮新增 `bench/real/` **真实负载**。
> 诊断码仍 **102**；内建名仍 **32** 行；无新诊断码/新内建。

## 1. 背景（R20 前）

- `bench/` 现有 20 个**微基准**（`fib`/`arr2d`/`matvec`/`popcount`/`sieve`/`sort_small`…），`scripts/bench.ps1` 对照 C/Rust 基线；01 §4.3 / GAP-13 明确：**性能证据必须是真实负载基准，不许微基准充数**。GAP-25 仍缺「真实负载基准」。
- 另：GAP-25 的 H2 差分/五档/QEMU 五档都覆盖小确定程序；**长循环/大文本/大分配**的真实负载此前没有系统测过。
- R20 先写 6 个真实负载（Man + 同算法 C）；跑 `text_build`（4 万行 `format` + String 追加）时发现：**Man exe 崩溃 exit `-1073741571`（`0xC00000FD` = `STATUS_STACK_OVERFLOW`）**；二分：`text` 3 万行 OK、4 万行崩（≈1MB 默认栈）；`string` churn 1 万轮（无 format）exe OK → 定位到 `format` 的 `alloca { i8*, i64, i64 }`（24B）**内联在循环体**（每轮新栈槽，LLVM 非入口块 alloca 直到函数返回才回收）→ 4 万轮 ≈ 960KB + 其它 → 栈溢出。
- 同源问题：`emit_stmt`/`emit_rvalue` 里还有多处**内联 alloca**（`print`/`kprint` 缓冲、数组 `[v; N]`/字面量、`assert_eq` 切片临时、`StrToOwned` 结果槽、`&str` 胖指针槽、`Aggregate`（结构体/枚举/元组/slice/str）槽）——在循环/递归里每轮执行都吃栈。

## 2. P0 修复：循环内联 alloca → 函数入口块一次性 alloca（`crates/l-codegen-llvm/src/emit.rs`）

- **机制**：`FnCtx` 新增 `entry_allocas: Vec<String>` + `entry_alloca(decl) -> name`（分配临时名并登记 `  {name} = alloca ...` 到入口块清单）；`emit_fn` 把 `br label %bb0` **延后**到 body 生成完，再把 `entry_allocas` 发在 `br` 之前（入口块：局部槽 `%a{i}` → 参数写回 → entry_allocas → `br %bb0`）。
- **语义**：这些 alloca 大小在编译期固定、只在当前 MIR 语句内使用（先写后读、值在下次执行前已拷出/加载）；提升到入口块后每函数调用只分配一次、循环迭代复用 → 与局部槽一致；不改变值语义（`store zeroinitializer`/常量初始化/字段写仍在每次执行处）。
- **提升点（11 处）**：
  （R21 评审更正：下为 **10 个 `entry_alloca` 调用点**（format/print 共用 1 处；9 类槽），不是 11 处；R21 起加 4KB 上限，>4KB 大槽保持内联，见 R21 证据/P-78。）
  1. `emit_format_buffer`：`format`/`print` 的 String 槽 `{ i8*, i64, i64 }`（24B）→ 入口（**本次栈溢出的直接原因**）。
  2. `Rvalue::Repeat`：`[v; N]` 零/非零常量数组槽（`alloca {at}`）。
  3. `assert_eq` 切片区：`sa`/`sb` 数组槽（`alloca {at}, align 8`）。
  4. `kprint`：`alloca [64 x i8]` 缓冲。
  5. `StrToOwned`/`format_into` 的 `Result`/枚举结果槽 `alloca i8, i64 {size}, align {align}`。
  6. `&str` 常量胖指针槽 `alloca { i8*, i64 }, align {align}`。
  7. `Aggregate` 胖指针聚合槽 `alloca { i8*, i64 }, align 8`（R16 修复后的 16B 槽）。
  8. `Aggregate` 一般槽 `alloca i8, i64 {size}, align {align}`（结构体/枚举/元组/slice/str/数组）。
- **IR 证据**（`real_bench.rs::loop_inline_allocas_are_hoisted_to_entry_block`）：`main` 内所有 `alloca` 都在 `bb0:` 之前；`bb0:` 之后无 `= alloca`；6 万轮 `format` + `[i64; 4]` 字面量 `-O2` 运行 exit 0（修复前 4 万轮即 `0xC00000FD`）。
- **边界/保守性**：`#[naked]` 函数原本不发任何 `br`/局部槽；若函数只有 entry_allocas 也会补 `br`（与有局部时一致）；`-g` 调试信息的 `!dbg` 只挂在 body 指令（allocas 无 `!dbg`，与既有局部槽一致）；递归函数每次调用仍各自分配（正确）；**未改**：`alloca` 动态大小路径（若有）与 helper 函数体（helper 入口块本来只执行一次）。

## 3. 真实负载基准（`bench/real/`，6 项；Man + C 同逻辑/同数据/同校验和（语义等价实现））

| 负载 | 类型 | 规模 | Man exe | C exe（clang -O2） | C/Man |
|---|---|---|---|---|---|
| `sort_heap` | 排序 | N=600000 LCG i64 堆排序 O(n log n) | 79.66ms | 77.93ms | 0.98 |
| `hashmap_kv` | 哈希表 | 32 万键插入/覆盖 + 64 万查询/条件删除 | 51.40ms | 33.48ms | 0.65 |
| `bytes_parse` | 字节解析 | 80 万数（~3.2MB）状态机解析求和 | 18.99ms | 16.79ms | 0.88 |
| `text_build` | 文本构建 | 40 万行 `format` + String 追加（~7MB） | 64.92ms | 68.33ms | 1.05 |
| `matmul` | 数值 | N=224 i64 矩阵乘（11.2M 乘加） | 23.75ms | 16.35ms | 0.69 |
| `alloc_churn` | 分配 churn | 12 万短命 `Vec<i64>` + 6 万短命 `String` | 29.91ms | 19.00ms | 0.64 |

- **校验和逐位一致**（Man == C == `workloads.json` 期望）：`sort_heap 655818401`、`hashmap_kv 356590083`、`bytes_parse 8803574`、`text_build 234289587`、`matmul 92562621`、`alloc_churn 929882661`。
- **真中位 C/Man = 0.75**（R21 评审更正：R20 原报 0.88 是**上中位**；用 R20 原数据算真中位 = 0.786；R21 重测 6 项 = 0.75；>1 表示 Man 更快）→ **同量级**：R21 重测 Man 0.62–0.98× C；排序/文本构建持平，哈希表/矩阵乘/分配 churn 约慢 1.3–1.6×。
- **口径（如实，R21 评审补全）**：1 次预热 + 5 次计时取最小；单机（本机 Windows，后台负载存在噪声）；Man `-O2` **默认整数溢出检查开启**（C `-O2` 无检查，对 Man 偏保守）；**语义等价实现**（不是逐指令相同）：C 侧多预分配缓冲/数组（`text_build` 32MB 缓冲、`bytes_parse` 8MB、`sort_heap`/`matmul` 数组），Man 侧用 `Vec`/`String` 增长；哈希表 C 基线为同逻辑开放寻址+墓碑表（表长 2^21；Man 内建 HashMap 有增长/负载因子策略，二者内部实现不同、逻辑语义一致）；`alloc_churn` C 按 Man Vec/String 的倍增策略 realloc、每轮 free；计时**不设门限**（只作证据，避免噪声假警报）。**不宣称全面超越 C**（D73–D75）。
- 报告：`docs/l9.5/real-bench-report.json`（`man-real-bench-report/v1`：per-load `man_ms`/`c_ms`/`speed_c_over_man`/`checksum`/`checksum_match`、`median_c_over_man`、`all_checksum_match`、host/lanc/clang/reps/note）；采集脚本 `scripts/real-bench.ps1`（`-Only`/`-Reps`/`-Json`/`-SkipC`；预热 + 校验和逐次校验；UTF-8 BOM + ParseFile 0 错误）；目录 `bench/real/workloads.json`（`man-real-workloads/v1`）。
- 负载源：`bench/real/{sort_heap,hashmap_kv,bytes_parse,text_build,matmul,alloc_churn}.{man,c}`（Man 侧：`Vec`/`String`/`HashMap`/`format`/切片与自动析构；C 侧：malloc/realloc/free + 简单哈希表 + snprintf）。

## 4. 测试

- `crates/lanc/tests/real_bench.rs` **3 项**：
  1. `real_workloads_match_expected_checksums_and_c_baseline`：6 个 Man 负载 `--check` 过、`lanc -O2` 构建、运行输出 == 目录期望 `CHECKSUM`、两次运行一致；C 若找到 clang（`MAN_LLVM`/`C:\Users\20823\llvm\bin\clang.exe`/PATH）则 `clang -O2` 构建并断言输出与 Man 逐位相同（**无 clang 环境跳过并打提示**，如 CI）。
  2. `real_workload_catalog_and_report_contract`：≥6 项、六类（sort/hashmap/parse/text/numeric/alloc）齐全、Man/C 源在、`scale` 非空、`expected_checksum` 格式；`scripts/real-bench.ps1` 存在；报告 `real-bench-report.json` 存在、schema、`all_checksum_match: true`、中位比、每负载名与校验和。
  3. `loop_inline_allocas_are_hoisted_to_entry_block`：IR 断言 main 的 alloca 全在 `bb0:` 前/之后无内联 alloca；6 万轮 `format`+数组字面量 `-O2` 运行 exit 0（修复前 4 万轮栈溢出）。
  - 实测 **3/3 过**（30.47s；含 C 构建+运行与 6 负载两次运行）。
- 定向回归（R20 改动 = codegen alloca 位置）：`cargo test -p l-codegen-llvm` 全过；`lanc` 测试：`checks` 383/1 ignored、`conformance` 15（456.80s）、`cli`、`dap`、`lsp`、`fmt`、`test_cmd`、`user_ptr` 3、`user_range`、`user_copy`、`user_rw_checked`、`box_heap` 5、`box_field_move` 2、`enum_drop`、`closure_owned_capture`、`ref_container_borrow`、`array_init` 2、`init_flow` 3、`partial_init` 2、`for_borrow` 2、`field_moves` 3、`replace_drop` 2、`replace_swap`、`move_borrow`、`move_out_of_ref`、`foreach_ownership`、`audit_cap`、`cap_lifecycle`、`hashmap` 4、`user_addr_limit_32` 3、`user_bytes_checked`、`user_overlap_addr`、`real_bench` 3 等（详见 precheck/门）。

## 5. 回归、precheck、门、P-51、提交（回填）

- **precheck 1（2026-12-20 19:55:21–20:09:42，≈861s；开跑 HEAD `a2bd79e`（R19 收口；修复 AI 窗口 423–462 已收尾；D91 门中只读/待命）**：musl 0、crates 0、`--bin lanc` 68、lanc 0、fmt 0 → **74 行 / 963 passed / 0 failed / 1 ignored**（`checks` 383/1 ignored、`conformance` 15、`real_bench` 3、`user_ptr` 3、`user_range`、`user_copy`、`user_rw_checked`、`box_heap` 5、`box_field_move` 2、`enum_drop`、`closure_owned_capture`、`ref_container_borrow`、`array_init` 2、`init_flow` 3、`partial_init` 2、`for_borrow` 2、`field_moves` 3、`replace_drop` 2、`replace_swap`、`move_borrow`、`move_out_of_ref`、`foreach_ownership`、`audit_cap`、`cap_lifecycle`、`hashmap` 4、`user_addr_limit_32` 3、`user_bytes_checked`、`user_overlap_addr`、`cli` 64、`test_cmd` 26 等），**但 clippy=101**：`crates/lanc/tests/real_bench.rs` `unused_mut`（`let mut c = Command::new(&cexe)`）+ `clippy::let_and_return`（`c`）→ 改为 `run_capture(Command::new(&cexe))`；`cargo clippy -p lanc --test real_bench -- -D warnings` 复跑过。**precheck 2（专注项，20:10:01–20:10:31，≈30s；同 HEAD `a2bd79e` + R20）**：`cargo check --target x86_64-unknown-linux-musl` 0、`real_bench` 3/3、clippy all-targets 0、fmt 0 → **全过**（precheck 1 已把其余 963 项跑全过，只改测试文件 clippy 两处后复跑专注项）。
- **官方门尝试 1 通过（2026-12-20 20:10:31–20:26:27，≈955.7s；开跑 HEAD `a2bd79e`（R19 收口；树含 R20 未提交改动；D91 门中修复 AI 只读/待命 → 窗内无提交）**：**exit 0 / 1648 passed / 0 failed / 6 ignored / 139 行 / 955.7s / `QUALITY GATE PASSED` / 门后孤儿 0**；fmt 0、clippy 0、Linux musl 过；QEMU boot smoke + H1 fuzz；`checks` 383/1 ignored、`cli` 64、`bin` 68、`dap` 107、`lsp` 8、`fmt` 7、`test_cmd` 26、`conformance` 15（完整：QEMU 五档 15 次 + 随机种子 4 + positive 108/negative 118）、**`real_bench` 3**、`init_flow` 3、`partial_init` 2、`replace_drop` 2、`field_moves` 3、`replace_swap` 2、`array_init` 2、`for_borrow` 2、`foreach_ownership` 3、`box_field_move` 2、`box_heap` 5、`user_ptr` 3、`user_addr_limit_32` 3、`hashmap` 4、`audit_cap` 2、`cap_lifecycle` 3 等。**P-51**：窗内无提交（修复 AI 窗口 423–462 已收尾待命）→ 无需 P-51 复跑（门即稳定树；R20 改动全在门快照工作树内）→ **最终 1648 = 门 1648 + 0**（R19 1645 + `real_bench.rs` 新增 3 项）。**D91 实测**：precheck 2 次（第 1 次仅 clippy 失败）+ 门 1 次；本轮无门重试/无并发 flake；门 955.7s（较 R19 1053.7s 短；含 real_bench ~30s 与完整 conformance）；一次通过。
- **P-51**：窗内无提交 → 无需 P-51 复跑（门即稳定树；R20 改动在门快照工作树内）；见上。
- 测试总数：**门 1648** → **最终 1648**（= 门 1648 + 0；R19 1645 + `real_bench.rs` 新增 3 项）；诊断码 **102**。
- **CI**：R19 `a2bd79e` ci success + release success；修复 AI 423–462 已收尾（无新代码）；**R20 推送后 pending（R21 回填）**。
- **提交**：**`b4fc78c`**（24 文件 +1331/−43：`emit.rs`、`real_bench.rs`、`bench/real/`（12 源+workloads.json）、`scripts/real-bench.ps1`、`real-bench-report.json`、证据、P-77、17/22/三环/21 §310、R19 CI 回填）+ 状态提交（HANDOFF/交接/manifest/台账/hash/CI 回填）；**门后孤儿 0**。

## 6. 边界（如实）与后续

- 真实负载 = **6 个单机中小负载**（20–80ms/项）：覆盖排序/哈希表/解析/文本/数值/分配；**未**覆盖：真实大应用（自举编译器/编辑器/HTTP/JSON/SQL 等）、I/O/网络、多线程、内存峰值（RSS）、多机/多核/统计显著性（只取最小、单机 5 次）、32 位/跨平台（仅本机 Windows x86_64）。
- 计时**不进 gate 门限**（只做证据）；报告为一次采集（`generated_at` 2026-12-20 19:36 +08:00）；重跑会因后台负载有 ±10–20% 波动；`bytes_parse`/`alloc_churn` 单项 ~20–30ms 偏短，噪声占比更高。
- Man 侧所有基准默认开启整数溢出检查（`-O2`），未用 `unchecked`/`unsafe` 特化；未做手写优化（如 `unchecked` 热循环、`--loop-vec-width`）；C 侧 `-O2` 自动向量化可能受益（matmul 等）。
- 仍缺（D90：全部 1.0 必做）：H2 夜间全量随机重跑（30 例+）、独立评审、Linux 宿主原生全量、parser 完整等价性、真实负载扩展到更多场景/内存峰值/跨机；GAP-25 仍 🟡；GAP-13 部分关闭（真实负载 6 项 + C 对照 + 报告已落，仍缺多机统计/独立复核/更大真实应用）。
- 仍缺（D90 全部 1.0 必做）：GAP-03（字段级运行时 drop 标志、FnMut/FnOnce、动态下标元素移出/部分 move、`*r` 引用 T/更广自别名、自定义迭代器/`while let`、经 `&mut` 引用写非 Copy 结构体字段、元组源语法、OQ-U-07/08/09、线程/锁/SMP/litmus）；GAP-07（`validate`/EFAULT、页表/CR3、TOCTOU、DMA、`cap_revoke_all(domain)`、32 位 `String`/`Vec`/`HashMap`/含胖字段聚合、32 位低地址用户内存）；GAP-25 余项；GL-11c 剩余（HashMap 其他键值/`Entry`/`for`/`try_reserve`/`shrink_to_fit`/Box 剩余/std/async/TLS/threads）；GL-04b、GL-11a/b/d/f–k、GL-08/09/10、手册/dogfood/契约、COMMON-01。
- **GAP-25 仍 🟡；Gate-L 未过、无发布**；诊断码 **102**；测试数以官方门为准。

## 7. R21 评审更正（2026-12-20，独立评审 `independent-review-2026-12-20.md`）

- **中位**：R20 原报「中位 C/Man 0.88」是**上中位**（6 项取排序后第 4 个 0.884）；用 R20 原数据算真中位 = (0.688+0.884)/2 = **0.786**；R21 改脚本真中位并重测 = **0.75**（0.62/0.67/0.72/0.78/0.96/0.98；Man/C ms：76.26/74.54、47.47/34.14、20.38/15.97、64.29/61.84、24.15/16.11、29.69/18.34；校验和不变）。详见 R21 证据。
- **来源/原始样本**：R21 报告新增 `lanc_version`/`clang_version`/`git_head`/`man_samples_ms`/`c_samples_ms`/`median_definition`；`real_bench.rs` 数值校验真中位、逐行 `checksum_match`、速度>0。
- **口径**：改为「同逻辑/同数据/同校验和（语义等价实现）」并披露 C 预分配 vs Man 增长等内存策略；修正 6 个 Man 源文件头注释的旧规模。
- **测试**：`real_bench.rs` 3→4 项（+alloca 4KB 上限）；R20 的 `loop_inline_allocas_are_hoisted_to_entry_block` prologue 断言收紧。
- 以上不改 R20 的结论（同量级；不宣称全面超越；Man 0.62–0.98× C）。
