# 主线真实未完成/未验证清单与交班（2027-01-02，Round 40/40）

> 按用户 2027-01-02 纠正编写。此前阶段 10–29 的“主线收口/阶段核验收口”写法**全部作废**；那些轮次多数只是现状核查、文档同步、轻量回归或定向测试，**不是 GL/GAP 清单完成，也不关闭 Gate-L/Gate/IR**。阶段 30 只跑了 `cargo fmt --all -- --check` 与 `cargo check --workspace`；阶段 31 只跑了 1 项 Man↔C 差分 smoke（通过，约 80.17s），**不是全量 conformance/差分/probes**。**Gate-L NOT_PASSED；1.0 未完成；不称 clean；不发布；P0 不 waiver；保持当前 goal、不重置、不新开会话。** Round 38 已实际实现 `std::fs::read_dir`（见第 1 节 GL-08 行）；GL-08/GAP-20 仍未关闭，其余未完成/未验证项不变。 Round 39 修复 `ISS-20270101-09`（`manual-fragments-check.ps1` 默认教程证据路径 → v036；默认运行 PASS，FIXED-待复核；提交 b85884e05）；GL-05/GL-07 仍未闭。 Round 40 仅做交班收尾/真实状态核对，无新实现（上一主线会话记录）；**当前主线会话（goal-4495017e…）Round 40/40 已按 D530 交班，见 §5；40 轮边界已到，语言清单仍未完成，目标保持 active、不标完成**。

## 1. 有实际代码增量的批次（仍不关闭 GL/GAP）

| 项 | 已落（摘要） | 仍未完成/未闭 |
|---|---|---|
| GL-11a / GAP-28 | 阶段 1–4：const 泛型参数、泛型 impl coherence、const 泛型 trait impl/约束、`Vec` owned for-each、OQ-U-09 `v[i]` tombstone 等实现与测试 | GL-11a/GAP-28 仍未闭；清单其余项与全量签核未完成 |
| GL-04a / GL-11i / GAP-06 | 阶段 5：Drop trait、泛型 move、pattern binding、`panic=abort` 规则等实现；后续 drop_frontend 16/16、enum_drop 3/3、replace_drop 2/2 仅作回归 | GL-04a/GL-11i/GAP-06 未闭；dogfood 手动 free=0 审计、完整回归、独立复核未做 |
| GL-04f | 阶段 8：`MatchPat::Destructure` 复用 `Pat`，match 元组/嵌套元组/元组结构体/具名结构体/Box 解构模式与守卫实现（29e4269a5）；测试通过 | GL-04f 未闭（清单未过；其他语法人体工程学/全量签核未完成） |
| GL-08 / GAP-20 | 阶段 9：`std` 命名空间、host std 首批（std::env/fs/io/time/process/alloc 等）、平台能力门/PlatformSpec 部分实现；**阶段 38（Round 38/40，实际实现）**：新增 `std::fs::read_dir(path: &str) -> Option<Vec<String>>`（目录扫描；正例/空目录/缺失目录与 freestanding/arity/type 负例通过；提交 d4d6a1bae） | GL-08/GAP-20 未闭；`metadata`/`threads`/`io::Write`/allocator/Region/OOM/PlatformSpec 完整契约、host std 全量验收、编辑器/UI 验收未完成 |
| GL-11c / GAP-30 | 阶段 11：`Box`/`HashMap`/`Vec`/`String` 部分 API、`std::alloc::try_alloc/try_alloc_zeroed`、`std::io`、`std::fs`、`std::env`/`std::process` 等实现；std_runtime 19/19、oom_injection 3/3、std_module 3/3、platform 19/19 | GL-11c/GAP-30 未闭；threads/TLS/async/事件循环、allocator/Region/OOM 全量、完整 std 系统子集未完成 |

## 2. 仅现状核查/文档/轻量回归/仅测试（无本轮实现增量）

| 项/阶段 | 本轮实际做了什么或已有证据 | 未完成/未验证（不得写成已实现/已收口） |
|---|---|---|
| GL-04b 用户泛型 | 当前主线会话（goal-4495017e…）Round 27–40 已落多项增量（非泛型 struct/enum 关联函数方法级泛型、枚举关联函数、显式方法 turbofish、const 泛型 impl 关联函数、trait/impl const 与方法级泛型组合、const 调用结果链式推断、裸泛型枚举模式 scrutinee 推断、coherence trait 泛型实参比较、未实例化泛型模板轻量检查含未知类型名/重复 let/重复参数；证据见提交链与 tests/generics.rs 47/47 等） | GL-04b/GAP-05 未闭；仍缺 HashMap<K,V> 全泛型 dogfood（依赖 GL-11c）、未实例化泛型体完整语义检查（类型/借用仍需实例化；当前仅轻量检查）、coherence 更完整规则；未做全量门/最终验证/独立复核 |
| GL-04e 包可见性 | 清单仍列未完成；仓库已有 `package_visibility.rs` / `E-ITEM-INTERNAL` 实现与测试文件（本轮未跑、未新增）；本轮无实现增量 | 清单状态与代码/测试需 Lead 核对（不能据本轮宣称完成）；GL-04e 未关闭 |
| GL-04c / GAP-03（阶段 6/14/20/29） | 既有 GL-04c M1 静态契约已落；仅回归 atomics 6/6、l-types send_sync 10/10、isr_ 10/10、critical_section 5/5；isr_async 3 项在本环境失败，isr_shared 未跑 | GAP-03(仍 P0)/GL-04c/GL-11c 未闭；Mutex/线程 API/TLS、数据竞争/HB 静态检查与 HB 进借用（CONC-1/5）、SMP/litmus、优先级/锁序/irqsave 组合、QEMU 双核/真机未做 |
| GL-04d / GL-11g / GAP-07（阶段 7/15/21） | 仅语言层/用户层回归（cap_lifecycle 3、user_* 系列、audit_cap 2 等；user_addr_limit_32 2/3，1 项 QEMU riscv32 环境失败），无本轮 OS 实现 | GL-04d/GL-11g/GAP-07 未闭；页表/CR3/映射权限、validate/EFAULT、TOCTOU、在途 DMA/IOMMU、MMIO 解映射/设备复位/任务重启、跨包域/链接分节、syscall 边界、cap_revoke_all(domain) 未做（需 OS/硬件/Lead 设计） |
| GL-11b / GAP-29（阶段 10） | 仅新增/运行 NLL 测试（nll 2/2、nll_driver 3/3、nll_kernel 3/3），无新实现 | GL-11b/GAP-29 未闭；真实驱动/内核借用模式、诊断解释、完整回归未验收 |
| GL-11d / GAP-31（阶段 12） | 仅整理既有 real_bench/QEMU 证据；未重跑性能/全量 QEMU/CI | GL-11d/GAP-31 未闭；x86_64/UEFI/Cortex-M/SBC、SMP/DMA/IOMMU、真实负载性能、独立评审未做 |
| GL-11e / GAP-24（阶段 13） | 仅既有 test_cmd 26/26、DAP 114 tests、global_debug_info 5 tests 证据留档 | GL-11e/GAP-24 未闭；DAP 多帧/CFI/完整变量/panic 帧/跨平台、lanc test 全量、CI/Linux 全量、full 安装包/干净 VM 未验收 |
| GL-11f / GAP-03（阶段 14） | 仅 atomics 6/6；isr_async 3 项本环境失败，isr_shared 未跑 | SMP/优先级/HB/弱内存/litmus/DMA/IOMMU 未做；GAP-03(P0) 未闭 |
| GL-11h / GAP-10（阶段 16） | 仅新增 ffi_c_abi 2 tests（`extern "C"` qsort 回调、`#[repr(C)]` div 结构体按值返回），全过；无本轮 ABI 实现 | GL-11h/GAP-10 未闭；ABI 版本化/版本化结构体、通用回调 ABI、可变参数 C、errno 约定、`#[link]`/`-l` C 库显式链接、GlobalAlloc/Region/Result AllocError、TLS/threads/async、io::Error/io::Write、Man↔C 双向互测未做 |
| GL-11i / GAP-06（阶段 17） | 仅 drop_frontend 16/16、enum_drop 3/3、replace_drop 2/2 回归 | GAP-06/GL-11i 未闭；dogfood 手动 free=0 审计、完整回归/独立复核未做 |
| GL-11j / GAP-25（阶段 18/31） | l-frontend contract 6/6、grammar_contract 5/5；阶段 31 仅 1 项 Man↔C 差分 smoke 通过（80.17s）；无全量运行 | GAP-25/GL-11j 未闭；conformance.rs 共 15 项未全量跑、miscompile_probes 991 项未跑、完整差分/多目标多 O 级矩阵/可复现证据/脚本化 CI/独立评审未做 |
| GL-11k / GL-10 / GAP-09/12（阶段 19/27） | 仅 edition 拒绝 1/1、checks deprecated 2/2、ffi_c_abi 2/2 定向回归/证据核对 | GL-11k/GL-10/GAP-09/GAP-12 未闭；edition-2 语义/迁移工具、feature gate/破坏性变更流程、ABI 版本化/布局兼容承诺、升级/降级/回滚、SBOM/签名/离线/干净 VM/全量 CI/签核未做 |
| GL-01（阶段 22） | 仅按 D518 口径整理现状/文档；未重跑 VM | GL-01 未闭；干净 Windows/Linux full 安装包、其他发行版/固定工具链/可复现证据、VM/CI 未验收 |
| GL-05（阶段 23） | `manual-verify.ps1` 34/34（正/负示例）；参考手册/示例集在库；**Round 39 修复 ISS-20270101-09**：`manual-fragments-check.ps1` 默认 `-TutorialJson` → v036，默认运行 0 failed invariants PASS（b85884e05，FIXED-待复核） | GL-05 未闭；全量手册-代码一致性、manual-qemu/manual-tutorial（D525 教程后置）、CI 复核未做 |
| GL-07（阶段 24） | `contract-all -CheckOnly`：attrs/keywords/cli PASS；diagnostics DRIFT（fail=1，18 章缺 4 码）；`gen-diag-list` 报缺 E-PLATFORM-NO-THREADS/NO-FS/NO-TIME/SPEC-CONFLICT；仅登记 ISS-20270102-01 | GL-07 未闭；18 章（Lead-owned）未同步、diagnostics 仍 fail=1；生成式对照/BI 对齐/CI 实跑回填未做 |
| GL-06（阶段 25） | `dogfood/editor-core/verify.ps1 -CheckOnly`：18 模块/91 tests/5,355 行 PASS；借用误报 0 | GL-06 未闭；仅 D0–D0.8 纯内存切片；文件打开/保存 D1、LSP stdio/诊断闭环 D4、Windows/Linux 双端、DAP/fmt/pkg 工具链、10k 行性能/内存/输入延迟、最终报告 D5 未做 |
| GL-09（阶段 26） | 仅 move_borrow 3/3、init_flow 11/11 轻量回归 | GL-09 未关闭、补充门未过；GAP-03/04/06/07/08/09/10/11/12/17/20/22/23/24/25/28/29/30/31 等未闭（以 22 章/清单为准） |
| OQ-U-08（阶段 29） | 仅 atomics 6/6、l-types send_sync 10/10 回归；GL-04c M1 既有静态契约 | OQ-U-08/GAP-03/GL-11c 未闭；Mutex/线程/TLS/HB 借用/SMP/litmus/优先级/锁序未做 |
| COMMON-01（阶段 28） | 仅只读核对语言仓 LICENSE 5,165 B、SHA256 `9d9ca1304a6dc11c92d4df7ad0c38c2575bfc911d98ba864a9e81f170292f2bc` 与既有 10/10 仓证据一致 | COMMON-01 未关闭；5 项均未签核；COMMON-01-4 实际使用未达成（无发布/无外部用户，D519 试用后置）；构建/SBOM/VM/抓包/断网观察/第三方审计/外部试用未复跑 |
| 最终验证入口（阶段 30/31） | 仅入口核对：`cargo fmt --all -- --check`、`cargo check --workspace` exit 0；1 项 Man↔C 差分 smoke 通过（80.17s） | 不是最终验证；D91 未运行/未通过；全量门/clippy/全量测试/契约/manual QEMU/CI/性能/全量 conformance/差分/probes 未跑 |

## 3. 全量门与最终验证：未执行/未通过

- **D91 全量门（阶段 30）**：仅 `cargo fmt --all -- --check` exit 0、`cargo check --workspace` exit 0；未跑 clippy、Linux musl check、evidence-counts、全量 `cargo test`、contract-all/contract-bi、manual-verify/manual-tutorial-check/manual-qemu-verify、QEMU boot smoke、H1 fuzz（120）、自包含工具链构建/验证。**D91 未通过。**
- **完整 conformance/差分/probes（阶段 31）**：仅 1 项 `man_vs_c_differential_smoke_matches_across_optimization_levels` 通过（约 80.17s）；未跑 conformance 其余 14 项、miscompile_probes 991 项、跨目标/多优化级矩阵、完整差分/QEMU/CI/独立评审。**阶段 31 未完成，不是全量门通过。**
- **阶段 32–34**：全量 QEMU/跨目标/真机；CI/性能/独立复核/verify/L2/文档验收；外部人工审计/试用/用户决策项——**均未开始**。
- **最终验证前置未满足**：语言清单（GL/GAP/COMMON-01）未真正完成；阶段 30–31 只是提前做的轻量核验，不构成“进入/完成最终验证”。D514 仍禁止运行全量测试，等待真正清单完成后的最终验证。

## 4. 交接与剩余轮次（40 轮边界）

- 当前：**Round 40/40；40 轮边界已到**。阶段计划已改为真实状态，本文件为真实未完成/未验证清单；无自动下一轮。
- 已做：Round 38 实际实现 `std::fs::read_dir`（GL-08 部分）；Round 39 修复 `ISS-20270101-09`（`manual-fragments-check.ps1` 默认 v036；FIXED-待复核）；Round 40 仅做交班收尾/真实状态核对，无新实现。
- 未完成：语言清单仍未完成；GL/GAP/IR 未关闭；Gate-L NOT_PASSED；D91 全量门、完整 conformance/差分/probes、全量 QEMU/跨目标/真机、CI/性能/独立复核/verify/L2/文档验收、外部审计/试用均未通过或未做。
- 续点（下一次接手时优先）：
  1. 先读本文件与阶段计划的“真实状态”横幅，不依赖旧“收口”叙述；核对 `git log -1` 与工作树；保留既有非主线 WIP，不 reset/clean/不提交。
  2. Lead/fixer：修 18 章缺 4 码（ISS-20270102-01），并统一清单/规范中陈旧状态（如 GL-04e 已有实现/测试但清单仍列未完成）。
  3. 继续未完成的实现/验证项：GL-04b 用户泛型、GL-04e 包可见性核对、GL-04f 余项、GL-08 `metadata`/threads/`io::Write`/allocator/`Region`、GL-06 dogfood D1/D4、GL-11d/e/f/g/j/k 等；P0 GAP-03/07/25 不 waiver。
  4. 只有清单真正完成后，才恢复 D91 全量门/完整 conformance/差分/probes/全量 QEMU/CI/性能/独立复核/verify/L2/外部审计；当前 D514 禁止提前运行全量测试。
- 交 Lead/fixer/接手方：按 D530 交班；不联系旧会话；不发布；不称 clean；不关闭 Gate/GL/IR；目标保持 active、不标完成。最终验证/全量门/外部审计/试用/签核需在清单真正完成后安排。

## 5. 当前主线会话（goal-4495017e-709b-4c12-940e-9e04b7691831；D531 接手）Round 40/40 交班补充（2027-01-02）

- **范围/状态**：本会话延续 GL-04b 用户泛型（R2 未完成）；Round 40/40 轮用尽，未进入 R3/最终验证。GL-04b/GAP-05 **未关闭**；Gate-L **NOT_PASSED**；1.0 未完成；不称 clean、不发布、不关 Gate/GL/IR、P0 不 waiver。
- **本会话后段（R27–R40）实际实现增量**：非泛型 struct/enum 的 inherent 关联函数方法级泛型；枚举关联函数（resolve 枚举调用变体优先/关联函数 `AssocName`，未知变体仍 `E-VARIANT-UNKNOWN`）；关联函数显式方法 turbofish（`Type::method::<T>(..)`，parser AST `GenericPath.method_type_args`）；带 const 形参的泛型 impl 关联函数方法级泛型；泛型 trait/impl 自身 const 形参与方法级泛型组合；const 泛型调用结果链式推断（`mk::<3>().same::<bool>(true)` 等）；裸泛型枚举模式按 scrutinee 推断（match/if let/let-else）；coherence 同时比较 trait 泛型实参（`Show<i64>`/`Show<u8>` 可共存，真正重叠仍报）；未实例化泛型模板轻量检查（重复类型形参、重复字段/变体/方法/参数名、同一块重复 `let`、循环外 `break`/`continue`、未知类型名（签名/字段/体内类型位置/类型形参默认值/约束实参/const 形参类型/impl self 与 trait 实参 → `E-TYPE-UNKNOWN`），含 trait 方法级泛型模板）。提交链：`1a6be2069` → `6df1d6ac3` → `c706dc386` → `0c0c1a2cb` → `e327f1819` → `c1a7f7802` → `bf8946a60` → `7474abe95` → `19e71a828` → `4774392ab` → `f0465714b` → Round 40 HEAD。
- **本轮（R40）定向验证**：`tests/generics.rs` 47/47；`coherence_trait_args` 2/2；`generic_enum_pattern_infer` 2/2；`const_generic_result_chain` 2/2；`assoc_fn_const_impl` 2/2；`trait_method_const_combo` 1/1；`trait_method_const` 2/2；`assoc_fn_turbofish` 2/2；`assoc_fn_non_generic` 1/1；`assoc_fn_const` 2/2；`method_const_result` 1/1；`uninstantiated_generic_checks` 3/3；const 泛型四文件共 47/47；`checks trait` 13/13；`package_visibility` 15/15；l-hir `resolve` 22/22、`visibility` 13/13；l-frontend parser 32/32、contract 6/6、dump 3/3；`cargo fmt --all -- --check`、`cargo check --workspace`、`python scripts/doc_budget.py`（0 failures、3 既有 WARN）通过；`tests/conformance.rs --no-run` 编译通过（未运行完整 conformance）。
- **GL-04b 剩余/续点**：① `HashMap<K,V>` 全泛型 dogfood（当前内建 HashMap 仅 i64,i64，依赖 GL-11c）；② 未实例化泛型体完整语义检查（当前仅声明/体轻量检查；完整类型检查/借用检查仍需实例化；泛型模板体内未知函数名、类型错误等仍未在未实例化时检查）；③ coherence 更完整规则/冲突诊断（声明期重叠已比较 trait 泛型实参与 Self 模式，但泛型约束在 coherence 中保守视为可满足；默认 const 实参尾部补齐有限）；④ 其余 Vec/Map 级容器 dogfood/包名字规则等按 22 GAP-05 清单。
- **约束（D514/D517/D519/D525/D530）**：未运行全量门/完整 conformance/QEMU/CI/性能/独立复核（留待清单真正完成后的最终验证）；工作区既有非主线 WIP（`docs/l9.5/gl-05-qemu-verify-2026-12-22.json`、`docs/manual/00-零基础教程.md` 及既有未跟踪 gl-05/dist/scripts 文件）不 reset/clean/不提交；按 D530 由 Lead 用新顶层主线会话接班；不联系/恢复旧会话；不新建第二 goal；教程最后；不称 clean/不关 Gate/GL/IR/不发布。
