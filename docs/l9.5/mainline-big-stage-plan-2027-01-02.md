# Man Gate-L 语言清单 · 大环节阶段计划（1 轮 = 1 整个大环节）

> 用户 2027-01-02 指令：每轮必须直接跑完一个完整大环节（完整 GL 项/大章/阶段），
> 直到整个语言清单全部写完并收口；上下文压缩不结束本轮，极限时干净提交+写续点，
> 下一轮继续同一大环节。本文件只作主线工作划分，不改清单范围/顺序；Lead 文件由 Lead 维护。
> 2027-01-02 第 4 轮调整：原阶段 3 组合过大，拆为阶段 3（coherence/约束，本轮收口）与阶段 4
> （OQ-U-09 余项）；预留缓冲由 7 个压到 6 个，总阶段数仍为 40。

## 阶段（≤40；每轮推进 1 个，完成后再下一个）

1. GL-11a：非标量 const 泛型参数（`const E: P`/`const E: K`：解析、聚合池/稳定键、const fn 实参/默认值/返回、泛型类型实参、顶层 const 别名、字段/match、类型不匹配诊断）——**已收口（47b7b2cbb）**
2. GL-11a：`Vec` owned 消费式 for-each（`for x in v` / Box<Vec<T>> 值遍历逐元素移出、break/转存/自动 Drop；`vec_len` 清空）——**已收口（3d2bbc445）**
3. GL-11a：泛型 impl coherence 与 const 泛型 trait impl / 约束——声明期同 trait impl 模式重叠检测（泛型类型参数、const 泛型参数/const 表达式变元、嵌套泛型、重复变元一致性、内建 Copy/Send/Sync 约束排除）、有界泛型 impl 与不重叠具体 impl 共存、未知用户 trait bound 声明期 `E-UNSUPPORTED`、const 泛型 trait 方法运行验证——**本轮（第 4 轮）收口**
4. OQ-U-09 余项：`v[i]` owned 元素 move-out 与 tombstone（Vec 运行时有效性位图/已移出槽位 drop glue 跳过、len 语义、push 复用、迭代/操作语义）；条件分支流敏感 move 收尾（root/field/array/Box 运行时 drop flags 已有，补 v[i] 元素级与边界用例）——**本轮（第 5 轮）收口**
5. GL-04a：Drop trait、pattern binding、泛型 move、panic=abort 规则——**本轮（第 6 轮）收口**（用户 `Drop` trait `impl Drop for S/E { fn drop(&mut self) }`：l-types 用户 Drop 类型集（非 Copy/needs_drop）、resolve 内建特殊 trait/`dyn Drop` 拒绝/非法实现拒绝、checker 直接调用 `Drop::drop` 拒绝/`element_copyable`/`#[no_alloc]` 拒绝/`T: Copy` 约束、mono Drop 类型非 Copy、codegen drop glue 先调用户析构再字段/载荷析构；pattern binding/泛型 move 经既有解构+单态化验证；panic=abort：trap/panic 不执行作用域末 Drop、无 unwind 清理（11 §3.5.4））
6. GL-04c 语言层收口：语言层静态契约（原子/fence、Send/Sync、CriticalSection/Shared、SpinLock/SpinGuard/Once/once_get、ISR-1..9 + CS/Guard/Once 效果与 ISR 禁令规则）现状同步至 23 章并回归验证；余项（Mutex/线程 API/TLS/Cell/RefCell → OQ-U-08/GL-11c；SMP/litmus/HB 借用/ARM QEMU → OQ-U-08 与最终验证）不在本阶段，GL-04c 不关闭——**本轮（第 7 轮）收口**
7. GL-04d 语言层收口：现有 Cap/UserPtr/拷贝校验/审计/32 位固定布局（cap_lifecycle 3、user_ptr 3、user_copy 3、user_range 2、user_rw_checked 2、user_bytes_checked 3、user_overlap_addr 2、audit_cap 2 全通过）现状/回归收口；余项（页表/CR3/映射权限、`validate`/EFAULT、TOCTOU、在途 DMA/IOMMU、MMIO 解映射/设备复位/任务重启、跨包域/链接分节、syscall 边界、`cap_revoke_all(domain)`（无任务/域模型）、32 位 hosted/OS）需 OS/硬件/Lead 设计 → 并入 GL-11g（阶段 15）与最终验证（阶段 30–34）；**GL-04d 不关闭**——本轮（第 8 轮）收口
8. GL-04f 余项（match 元组/元组结构体/结构体/Box 不可反驳解构模式语义）——**已收口（29e4269a5）**：已核查 `if let`/`while let`/`let ... else`/守卫均已支持；第 11 轮落地**明确诊断**：parser `parse_match_pat` 对 `(`（元组模式）、`Ident(`（元组结构体模式）、`Ident{`（结构体模式）报 `E-UNSUPPORTED`（「match 的元组/元组结构体/结构体模式尚未支持（GL-04f 余项）；先用 `let ...` 解构再 match 标量/枚举」），不再落到含糊的 E-PARSE-TOKEN/E-VARIANT-UNKNOWN，并保持解析恢复；测试 `tuple_syntax::match_tuple_struct_pattern_diagnostics_are_explicit`（tuple_syntax 7/7）、`l-frontend parser` 32/32 通过。**仍未实现语义**：`MatchPat` 无 Tuple/StructLike/Ref 变体（`MatchPat::` 匹配点 parser 11/resolve 40/mono 52/dump 7 处已定位；复用 `ast::Pat::Tuple/Struct/Box` 的 `let` 解构实现）。**第 12 轮调查**：AST 无 `Expr::Block`；`let` 模式去糖在 resolve.rs（`expand_pattern_binding`/`expand_struct_bindings` + 合成临时局部：Pat::Tuple/Struct/Box，Stmt::Let/IfLet/LetElse 路径；相关 ~6808–7415 行）；实现路线：`MatchPat` 增元组/结构体变体（或 match arm 直接用现有 `Pat`）→ resolve 对不可反驳模式复用现有 pattern-binding 展开（合成 scrutinee 临时 + 逐字段绑定）/if-let 守卫链降级 → 同步 parser/resolve/mono/dump 全部匹配点 → checker 绑定 move/Drop/穷尽性 + 正负例与 05 同步；**续点（第 13 轮继续同一大环节，未改代码）**；不关闭 GL-04f。
9. GL-08：Man std 模块、其余 `E-PLATFORM-*`、`try_*`/OOM 注入、ISS-02 接入
10. GL-11b：NLL/借用精度（GAP-29）
11. GL-11c：系统服务标准库（`Box`/`HashMap`/std/allocator/TLS/threads/async）
12. GL-11d：真实硬件/性能/独立验证（x86_64/UEFI/Cortex-M/SBC）
13. GL-11e：调试/测试/工具链（DAP 多帧/CFI/变量/panic 帧、`lanc test`、CI/Linux、full 安装包）
14. GL-11f：SMP/内存模型/ISR/DMA/IOMMU
15. GL-11g：Cap/UserPtr/撤销/地址空间
16. GL-11h：FFI/ABI/host std/PlatformSpec/allocator/C 库链接
17. GL-11i：Drop/RAII/panic=abort 收口（与 GL-04a 合并验收）
18. GL-11j：编译器正确性 GAP-25（conformance/探测/差分/跨目标/真实目标/独立评审）
19. GL-11k：稳定/ABI/edition（GL-10 收口）
20. GAP-03：ISR/并发内存模型与优先级/锁序收口
21. GAP-07：Cap/UserPtr/撤销收口
22. GL-01：glibc/工具链边界收口
23. GL-05：参考手册补全与收口
24. GL-06：契约生成/文档收口
25. GL-07：手册示例/dogfood 收口
26. GL-09：计划清单项收口
27. GL-10：稳定/edition/ABI 收口
28. COMMON-01：license/审计/运行态观察证据收口
29. OQ-U-08：线程/SpinLock/Mutex/Once/SMP/litmus/HB 借用/优先级/锁序
30. 最终验证：D91 全量门（构建/check/自包含工具链）
31. 最终验证：完整 conformance/差分/probes
32. 最终验证：全量 QEMU/跨目标/真机
33. 最终验证：CI/性能/独立复核/verify/L2/文档验收收口
34. 最终验证：外部人工审计/试用/用户决策项（仅剩外部依赖时等待）
35-40. 预留：上述大环节中发现的新缺口/回归修复/用户新增决策

## 当前进度

- 第 4 轮：阶段 3（GL-11a 泛型 impl coherence / const 泛型 trait impl / 约束声明期校验）已收口（fb66b4e2b）。
- 第 5 轮：阶段 4（OQ-U-09 `v[i]` owned move-out/tombstone：codegen 有效性位图助手、Vec 运行时全助手位图化、Vec 自动析构 glue 跳过死槽、HashMap 快照 Vec 位图、`VecTake`/`VecAlive`/`VecCompact` MIR、checker/borrow/move/DCE/verify/print 接入）已收口（52a567d68）；条件分支流敏感 move 既有测试与探针验证通过。
- 第 6 轮：阶段 5（GL-04a：用户 `Drop` trait/RAII、泛型 move、pattern binding、`#[no_alloc]` 自定义 Drop 拒绝、panic=abort 规则与文档/测试）已收口（b93070f05）。
- 第 7 轮：阶段 6（GL-04c 语言层收口：23 章现状/契约同步 + 既有 GL-04c 规则回归验证）已收口（ae73ed0c1）；不关闭 GL-04c。
- 第 8 轮：阶段 7（GL-04d 语言层收口：Cap/UserPtr/拷贝校验/审计/32 位回归验证 19/19 通过；余项需 OS/硬件/Lead 设计，已归 GL-11g 与最终验证；不关闭 GL-04d）已收口（8e53e0c67）。
- 第 9 轮：阶段 8（GL-04f 余项）**进行中（未完成）**——调查确认 `if let`/`while let`/`let ... else`/`if` 守卫已支持（ast.rs GL-04f）；探针确认 match 模式仍不支持元组/元组结构体模式（`match t { (a,b)=>..}` → E-PARSE-TOKEN；`match p { P(a,b)=>..}` → E-VARIANT-UNKNOWN）；未改编译器代码；已提交续点 0abddee04。
- 第 10 轮：阶段 8 继续（进行中）——定位 MatchPat 匹配点；未改代码；续点 f8ebf3707。
- 第 11 轮：阶段 8 继续（进行中）——parser 明确诊断（`E-UNSUPPORTED`：元组/元组结构体/结构体 match 模式尚未支持）+ `tuple_syntax` 新测试通过（7/7）、`l-frontend parser` 32/32；语义实现仍未做；提交 df8789271。
- 第 12 轮：阶段 8 继续（进行中）——确认 AST 无 `Expr::Block`、`let` 模式去糖在 resolve.rs（`expand_pattern_binding`/`expand_struct_bindings`，Pat::Tuple/Struct/Box）；续点 3fcb30a1b。
- 第 13 轮：阶段 8 继续（进行中、未完成）——会话上下文极限，未改代码；**续点**：实现步骤已细化（先 `MatchPat::Tuple/StructLike` 或让 match arm 改用 `Pat`，让编译器列出 parser/resolve/mono/dump 全部匹配点逐一补全；resolve 复用 `expand_pattern_binding`/`expand_struct_bindings` 对不可反驳模式去糖；测试+05）；保持现有 E-UNSUPPORTED 过渡诊断直至语义完成；不关闭 GL-04f。
- 第 14 轮（新会话第 1 轮，goal-8e908c5e…）：阶段 8（GL-04f 余项：`match` 元组/嵌套元组/元组结构体/具名结构体/Box 不可反驳解构模式语义）**已收口（29e4269a5）**——`MatchPat::Destructure` 复用 `Pat`（parser 解析元组/元组结构体/结构体/Box，移除过渡 E-UNSUPPORTED）；resolve 去糖 scrutinee→合成临时+逐字段绑定（`HirExprKind::LetBlock` 值块，复用 let 解构校验/嵌套/Drop 顺序）；带守卫臂 `match guard { true => body, _ => 后续 }`（绑定须 Copy/纯数据否则 E-UNSUPPORTED；全带守卫无兜底 E-MATCH-NON-EXHAUSTIVE；与变体/字面量混用 E-TYPE-MISMATCH；终止臂后不可达忽略）；`if let`/`while let` 解构与守卫同路；`const fn`/`const` 初值同语义；测试 `match_pat` 2 tests（元组/嵌套/元组结构体/结构体/Box/守卫/`if let`/`while let`/const fn/引用元组正例 + 13 负例）+ `tuple_syntax` 7/7 + `match_guard` 11/11 + `pattern_sugar` 14/14 + `let_else` 7/7 + `struct_pat` 2/2 + `box_pattern` 2/2 + `l-frontend`/`l-hir`/`l-mir`/`l-borrow` 单元测试 + `grammar_contract` 5/5 通过；文法 `MatchPat` 复用 TuplePat/BoxPat/StructPat（规则数 77 不变，样本 +G-S-108）、D508 归档 05 §4.1.1 同步；05 §3.10/03/13 最小同步；`doc_budget.py` failures=0。不关闭 GL-04f / Gate-L。
- 第 15 轮（新会话第 2 轮）：阶段 9（GL-08）**进行中（未完成）**——① Man 可见内建 `std` 命名空间（core/alloc 面 `std::str/String/Vec/HashMap/Box/mem` 与 2 段路径别名同映射；`use std::<module>::<name>` 导入；host 裸 `use std` 合法；未接入模块 host use 形式仍 E-LIB-NOT-FOUND、全限定调用 E-UNSUPPORTED 不假称可用）；② `E-PLATFORM-NO-{THREADS,FS,TIME}` 进 `codes::ALL` 并发射于全限定 `std::thread/fs/time::*`（`std::io`→NO-STDIO；`env/process`→STD-UNAVAILABLE；能力为真但未接入→E-UNSUPPORTED；6/9 码已接，`ALLOC-NOT-INJECTED` v1 复用 NO-ALLOC、`SPEC-CONFLICT`/`DEP-DIRECTION` 仍计划码）；③ 运行时 OOM 注入：`oom_injection` 2 tests（用户 malloc/free 失败计数：`box_try_new`/`vec_try_with_capacity`/`string_try_with_capacity`/`vec_try_push`/`string_try_push_str`/`hashmap_try_insert` 恢复/false 且不改值；`string_from`/`vec_push`/`box_new` panic→handler→abort；失败后计数清零恢复分配）；测试 `std_module` 3/3、`oom_injection` 2/2、`platform` 19/19、`env_platform` 3/3、`str/String/container` 别名 4/4、`l-hir` 单元全绿、`contract` 6/6、`grammar_contract` 5/5；24 章/12/13 手册/诊断表同步；`doc_budget.py` failures=0；提交 75a022c14。**续点（未做）**：host std 运行时 fs/process/env/thread/time/io 真实接入（类型/API/调用只明确报未接入）、`#[global_allocator]`/Region、`E-PLATFORM-ALLOC-NOT-INJECTED`/`SPEC-CONFLICT`/`DEP-DIRECTION`、target.json 收窄/源码冲突、`lanc env --json` std 路径与 doctor D3、`std/` 进根工作区/CI（ISS-02）、G8-2/G8-4；GL-08/GAP-17/GAP-20 不关闭。
- 第 16 轮（新会话第 3 轮）：阶段 9（GL-08）**进行中（未完成）**——① target 包能力收窄：`target.toml` 增可选 `has_os/has_threads/has_fs/has_alloc/has_stdio/has_time`（只能更窄；`PlatformSpec::narrow_with`）；比 triple 基底更宽 → `E-PLATFORM-SPEC-CONFLICT` 进 `codes::ALL` 并编译期拒绝（7/9 码已接；余 `ALLOC-NOT-INJECTED` v1 复用 NO-ALLOC、`DEP-DIRECTION`）；收窄值驱动全部分配/stdio/平台能力门（`target_capabilities` 5 tests、`l-types/tests/platform.rs` 8）；② `std/` 独立 Cargo 工作区接入 CI 独立 job `.github/workflows/std-runtime.yml`（Windows oracle；`cargo test --manifest-path std/Cargo.toml` 本地 56 passed/0 failed；不改根 Cargo.toml 嵌套工作区；ISS-02 部分落）；测试 `target_capabilities` 5/5、`platform` 19/19、`std_module` 3/3、`checks target_add` 9/9、`target_list` 1/1、`contract` 6/6；24 章/诊断表同步；`doc_budget.py` failures=0；提交 b761282f2。**续点（未做）**：host std 运行时 fs/process/env/thread/time/io 真实接入、`#[global_allocator]`/Region、`E-PLATFORM-ALLOC-NOT-INJECTED`/`DEP-DIRECTION`、`lanc env --json` std 路径与 doctor D3、G8-2/G8-4；GL-08/GAP-17/GAP-20 不关闭。
- 第 17 轮（新会话第 4 轮）：阶段 9（GL-08）**进行中（未完成）**——host std 运行时首切片落地（仅 64 位有 OS 目标）：`std::env::var(&str)->Option<String>`、`std::fs::read_to_string(&str)->Option<String>`、`std::fs::write_string(&str,&str)->bool`、`std::time::unix_seconds()->i64`、`std::process::exit(i64)->!`；全限定 `std::…` 或 `use std::<module>::<name>` 导入；`Callee::Lib{lib:"std"}` → checker 固定签名（&str/&String 同口径、元数/类型诊断）→ codegen 按需发 libc helper（getenv/strlen/fopen/fread/fwrite/fclose/time/exit + 现有 malloc/free；Windows `setlocale(LC_ALL=0, ".UTF-8")` 支持 UTF-8 路径；读文件循环扩容、缺失/读失败/非法 UTF-8 → None；write 写满才 true；`process.exit` 不再返回）；受平台能力门（freestanding fs/time/env/exit 分别 NO-FS/NO-TIME/STD-UNAVAILABLE）与 `has_alloc`（env::var/read_to_string 分配 → NO-ALLOC）约束；`std_module` host env 未接入负例改为 `env::args`；测试 `std_runtime` 4/4（写读回/缺失/写失败、`use` 导入+env+exit(9)、非法 UTF-8/空/10000 字节大文件、平台门+类型/元数负例）+ `std_module` 3/3、`platform` 19/19、`target_capabilities` 5/5、`oom_injection` 2/2、`env_platform` 3/3、`l-hir` 单元全绿；24 章 §4.3 现状/状态行、12/13 手册同步；`doc_budget.py` failures=0；提交 4e2a5106e。**续点（未做）**：G8-1 其余（`Path`/`File` 句柄、`process::args`/`env::args`/`vars`/`set_var`、`io::Error`、`stdout`/`stderr`、Unicode 迭代器）、G8-2 线程、G8-4 FFI/ABI、`#[global_allocator]`/Region、`E-PLATFORM-ALLOC-NOT-INJECTED`/`DEP-DIRECTION`、`lanc env --json` std 详情与 doctor D3、G8-1 Windows/Linux 双端实跑复核；GL-08/GAP-17/GAP-20 不关闭。
- 第 18 轮（新会话第 5 轮）：阶段 9（GL-08）**进行中（未完成）**——host std 运行时扩展：`std::env::set_var(&str,&str)->bool`（POSIX `setenv` / Windows `_putenv_s`；成功后本进程 `getenv` 可见）、`std::fs::remove(&str)->bool`、`std::fs::rename(&str,&str)->bool`（libc `remove`/`rename` 返回 0）、`std::io::print(&str)->bool`/`std::io::eprint(&str)->bool`（`fwrite`+`fflush` 到 stdout/stderr，写满才 true）；resolver/checker/codegen 导出表扩展（`Callee::Lib{lib:"std"}` + 固定签名；Windows `setlocale(0,".UTF-8")`；fwrite/fflush 声明去重；Linux stdout/stderr 全局 / Windows `__acrt_iob_func`）；`lanc doctor` D3 改为如实报告内建 std（不再 skip），doctor 测试改独立 `MAN_HOME`（避免受限环境 D2 误伤）；测试 `std_runtime` 6/6（新增 set_var+rename/remove、io print/eprint 捕获 stdout/stderr、负例 freestanding io→NO-STDIO、set_var 元数/rename 类型）+ `std_module` 3/3、`platform` 19/19、`target_capabilities` 5/5、`checks doctor` 9/9；24 章 §4.3/状态行、12/13 手册同步；`doc_budget.py` failures=0；提交 f72fb15af。**续点（未做）**：G8-1 余下（`Path`/`File` 句柄、`process::args`/`env::args`/`vars`、`io::Error`、`stdout`/`stderr` 句柄与 `io::Write` trait、Unicode 迭代器）、G8-2 线程、G8-4 FFI/ABI、`#[global_allocator]`/Region、`E-PLATFORM-ALLOC-NOT-INJECTED`/`DEP-DIRECTION`、`lanc env --json` std 详情、Windows/Linux 双端实跑复核；GL-08/GAP-17/GAP-20 不关闭。
- 第 19 轮（新会话第 6 轮）：阶段 9（GL-08）**进行中（未完成）**——host std 运行时再扩：`std::env::remove_var(&str)->bool`（POSIX `unsetenv` / Windows `_putenv_s(name,"")`）、`std::fs::append_string(&str,&str)->bool`（`fopen("ab")`+`fwrite`+`fclose`）、`std::fs::exists(&str)->bool`（`fopen("rb")` 可开即 true）、`std::time::sleep_ms(i64)->bool`（Windows `Sleep` 分块 / POSIX `nanosleep` 按剩余时间重试；负值 false、0ms true）；resolver/checker/codegen 表扩展；`lanc env --json` 增 `stdBuiltin: true`（冻结字段只增不改，`std` 路径仍为 MAN_HOME 安装目录）；测试 `std_runtime` **8/8**（新增 append/exists/remove_var 往返、sleep_ms 0/负值/1100ms 跨秒、freestanding sleep/remove_var 平台门、类型/元数负例）+ `std_module` 3/3、`env_platform` 2/2、`checks env_json` 1/1、`checks doctor` 9/9（前轮）；`doc_budget.py` failures=0；24 章 §4.3/状态行、12/13 手册同步；提交 446dd00ea。**续点（未做）**：G8-1 余下（`Path`/`File` 句柄、`process::args`/`env::args`/`vars`、`io::Error`、`stdout`/`stderr` 句柄与 `io::Write` trait、Unicode 迭代器）、G8-2 线程、G8-4 FFI/ABI、`#[global_allocator]`/Region、`E-PLATFORM-ALLOC-NOT-INJECTED`/`DEP-DIRECTION`、Windows/Linux 双端实跑复核；GL-08/GAP-17/GAP-20 不关闭。
- 下一轮：阶段 9（GL-08）继续——`std::process::args`/`env::args`/`vars`（host 入口 argc/argv 接入或平台 helper）、`Path`/`File`/`io::Error`、`stdout`/`stderr` 句柄与 `io::Write`。
- 约束不变：D514 轻量自检；D517 只提交自有文件；D524 教程后置；不关 Gate/GL/IR；P0 不 waiver；不称 clean；不发布。
