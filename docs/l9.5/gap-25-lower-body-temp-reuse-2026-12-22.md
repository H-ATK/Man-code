# GAP-25 P0：lowering body 临时/分配/快速路径——**溢出检查复用同一 bool 临时**（`flag = overflow_flag` → `flag = not flag` → `switch flag`；每 add/sub/mul 3 临时→2，readall 4k MIR **84,061→72,057 行（−14.3%）**、局部 160,006→120,005（−25%）、`storage_live` 16,006→12,005）+ **容量预留**（每局部表/块/入口块）+ **赋值快速路径**（`unmark_place` moved 为空、`mark_place_initialized` 简单整根、`target_needs_drop`/`same_place` 只算一次）——`MAN_LOWER_PROFILE3` 实测 lower body **227→191ms**（插桩态；new_local 42→30ms、assign rhs 120→110ms、post 25→21ms、let 39→29ms）；readall 40k A/B（同窗口、无插桩）中位 1.64→1.62s（≈−1–2%，噪声内）、4k 0.26→0.25s；H3 仍过；`l-mir/tests/lower.rs` 19→21；测试 1745→1747

> 台账：**B4** `docs/l9.5/mainline-40-rounds-2026-12-22-b4.md` R1（B4 新批首轮）；起点 HEAD `abc64eb6`（B4 重置提交；代码基线 = B3-R21 `cc359043`/`27afe491`；D93–D103 核对 `2e337df0`）。
> 性质：**GAP-25（P0 编译器正确性/性能）**——B3-R21 时 readall 40k 段：parse(lex 0.12+parser 0.10)≈0.24、resolve 0.217、**lower 0.234**、verify1 0.163、moves 0.155、check 0.082、dce 0.037。本轮临时插桩（`MAN_LOWER_PROFILE3=1`，**已移除**）定位 `lower_body` 主函数（readall 40k）：
> - **前**：`let=39ms(x40001)`、`assign=156ms(x40000)`（`place=1ms`、**`rhs=120ms`**、`post=25ms`）、`other=32ms(x1)`；`locals=160006`、`newlocal=42ms(x160006)`（≈262ns/局部）、`emit_stmts=520017`、`blocks=40004`。
> - 归因：① 每处 `+`/`-`/`*` 溢出检查占 **3 个临时**（结果 `t`、bool `flag`、bool `ok=not flag`）→ 40k add = 120k 临时（`new_local`×3 + `StorageLive`×3 + `StorageDead`×3）；② `new_local` 逐次 push 10 张表（`locals/live/initialized/init_fields/init_flags/may_init/flag_value_present/flag_def_false/drop_flag_locals/owned_locals`）+ `name.to_string()`，未预留 → 反复 realloc；③ `emit` 把 520k 条语句逐个 push 进入口块 `stmts/spans`（未预留）；④ 赋值 post：`unmark_place`（`dyn_match`+`move_key`+`retain`）、`mark_place_initialized`（`dyn_match`+`note_place_initialized_field_flags` 的 `move_key`+HashMap）、`dyn_match(&target)`（非 Use RHS 也查）、`place_needs_drop(&target)` 调 2 次——纯标量函数全走空转。
> - **后**：`let=29ms`、`assign=142ms`（`place=1ms`、**`rhs=110ms`**、`post=21ms`）、`other=20ms`；`locals=120005`（−40k = −25%）、`newlocal=30ms(x120005)`、`emit_stmts=440015`（−80k = −15.4%）、`blocks=40004`。**lower body 227→191ms（−36ms ≈ −16%；插桩态，含计时器开销下降）**。

## 1. 实现（`crates/l-mir/src/lower.rs` 单文件；+2 测试；其余零改动）

1. **`lower_checked_arith` 统一 + 复用 bool 临时**（`+`/`-`/`*` 同一路径；`--overflow-checks=off`/`unchecked` 早返回不变）：
   - 旧：`t = Binary(l,r)`；`flag = OverflowFlag(op,l,r,ty)`；`ok = new_live_temp(bool)`；`ok = Not(flag)`；`branch_on(ok, trap)`；`Use(t)`。
   - 新：`t = Binary(l,r)`；`flag = OverflowFlag(op,l,r,ty)`；**`flag = Not(flag)`**；`branch_on(flag, trap)`；`Use(t)`。
   - 等价：`flag` 先为溢出位、再取反 = 旧 `ok`；`switch flag` 真（无溢出）→ 继续、假（溢出）→ 共享 trap 块；`flag` 在该处之后不再使用（仅本次检查），复用安全。每处省 **1 个局部 + 1 StorageLive + 1 StorageDead**（40k add：−40k 局部、−80k 语句）。
2. **容量预留（`lower_body` 入口）**：按 `f.body.stmts.len()` 预估：`est_locals = stmts*2 + params + 8` 预留 10 张每局部表；`blocks.reserve(stmts/2 + 8)`；入口块 `stmts/spans.reserve(stmts*6)`（readall 40k：est=80k → 表 160k、blocks 40k+8、入口 480k（实际 440k））。纯容量提示，语义零变化；其它形状函数超出时按原增长（不丢数据）。
3. **赋值快速路径（`lower_stmt_inner` Assign + 辅助）**：
   - `unmark_place`：`if self.moved.is_empty() { return; }`（`retain` 空转、`dyn_match` 无副作用 → 等价；纯标量 40k 赋值省 `dyn_match`+`move_key`+`retain`）。
   - `mark_place_initialized`：`p.projections.is_empty() && initialized[root] == true && !dynamic_shapes.contains_key(root) && !field_flag_roots.contains_key(root)` → 直接 `mark_root_init_flag(root)` 返回（与旧流程严格等价：旧流程 `dyn_match`=None → `note_place_initialized_field_flags` 早返回 → root 已初始化 → 整根 `mark_root_init_flag`；有动态形状/字段 flag/未初始化根时仍走原逻辑）。
   - `target_needs_drop = self.place_needs_drop(&target)` 提到第一个条件前、两处复用（旧调 2 次；目标在两次之间未变）。
   - `same_place`：`self.dyn_match(&target)` 移入 `Rvalue::Use` 分支（非 Use 的 RHS 不可能与目标同地点 → 40k 次 `sum = sum + v_i` 的 Binary RHS 省 1 次 HashMap 查询）。
4. **未改**：MIR/verify/move_check/borrow/DCE/print/emit/codegen；`unchecked`/`--overflow-checks=off` 路径；`S/i64/u64` 等整数宽度与 signedness；`Binary` 结果计算；trap 共享块；诊断码（**仍 102**）；`mark_place_moved` 等其它路径。

## 2. 正确性

- **溢出检查语义**：溢出位 → 取反 → `switch`：真=无溢出继续、假=溢出跳共享 trap 块（`Panic`+`Unreachable`）；与旧 `ok=Not(flag)` 后 `switch ok` 逐位相同；`flag` 临时复用后不再被读（新 `ok` 无其它使用者）；`t = Binary(l,r)` 值计算与检查顺序不变；`unchecked`/`--overflow-checks=off` 早返回不变；`mul` 与 `add/sub` 现在同一条代码路径（旧 mul 分支与 add/sub 尾部逻辑相同，仅 `op` 固定 `Mul`）。
- **容量预留**：仅 `Vec::reserve`，不改变元素顺序/编号/内容；`locals` 等索引语义不变。
- **快速路径**：逐条对照见 §1.3；`moved` 空时 `unmark_place` 的 `retain` 恒为 no-op（`dyn_match` 仅查询）；`mark_place_initialized` 快速路径条件排除所有会改变行为的情形（动态下标/字段 flag/未初始化根）；`target_needs_drop` 两处之间无赋值/类型变更；`same_place` 的 `dyn_match(&target)` 只在 `Use` 分支被使用。
- **测试**：`crates/l-mir/tests/lower.rs` 19→**21**：
  - 新 `checked_arith_reuses_one_bool_temp_for_flag_and_not`：`_4 = overflow_flag(copy _0 Add copy _1)`、`_4 = not(copy _4) -> bool`（同一临时）、无 `_5 = not(`、`switch copy _4 { 1 -> bb2, otherwise -> bb1 }`、仅 1 个 `: bool;` 局部。
  - 新 `scalar_assigns_balance_storage_with_one_temp_per_checked_add`：40 let + 40 `sum = sum + v_i` → `storage_live=122`、`storage_dead=121`（返回槽只 Live）、`overflow_flag=40`、`= not(=40`、`add(copy =40`、无 `drop(`/`bitxor`/`<drop-flag`/`<fflag`（容量预留/快速路径/临时复用不丢赋值、不误装 flag、配平 StorageLive/Dead）。
  - 既有 `checked_add_sub_use_overflow_flag`/`scalar_only_function_releases_without_drop_scan`（R18）及其余 17 项（17→21 全过）；回归：crates 6 个 + lanc 29 定向（71 行/**1106** passed/0 failed/1 ignored）；`evidence-counts -Update` 见 §4；H3 通过；全量门 + 完整 conformance。

## 3. 性能证据

| 指标 | R21 / 前 | **B4-R1 后** | 变化 |
|---|---|---|---|
| readall 4k MIR 行数 | 84,061（R18/R21 记录） | **72,057** | **−14.3%** |
| readall 4k `storage_live` / `storage_dead` | 16,006 / 16,005 | **12,005 / 12,004** | **−25%** |
| readall 4k `overflow_flag` / `= not(` / `switch` | 4,001 / 4,001 / 4,001 | 4,001 / 4,001 / 4,001 | 同（flag 复用，数量不变） |
| readall 40k 局部（`locals`） | 160,006 | **120,005** | **−25%** |
| readall 40k MIR 语句（`emit_stmts`） | 520,017 | **440,015** | **−15.4%** |
| lower body 插桩（40k） | let 39 / assign 156（rhs 120, post 25）/ other 32 = **227ms** | let 29 / assign 142（rhs 110, post 21）/ other 20 = **191ms** | **−36ms ≈ −16%** |
| new_local 插桩（40k） | 42ms × 160,006（262ns） | **30ms × 120,005**（250ns） | −12ms |
| readall 40k `--check` A/B（同窗口 6 次） | 1.62 / 1.66 / 1.61 / 1.67 / 1.61 / 1.76（中位 1.64） | 1.65 / 1.63 / 1.61 / 1.72 / 1.61 / 1.59（中位 **1.62**） | ≈−1–2%（**噪声内**） |
| readall 4k `--check` A/B（同窗口 5 次） | 0.26 ×5 | 0.25 / 0.29 / 0.25 / 0.24 / 0.25（中位 **0.25**） | ≈−0.01s |
| H3（scale1） | R21：10k-fn 1.52s/146.6MB；100k-lines 2.19s/252.9MB | 10k-fn **1.48s**/143.2MB；10k-fields 0.28s；100k-lines **2.08s**/252.5MB；200-deep 0.29s；many-blocks-4k 0.57s；**STRESS PASSED** | 略好/噪声 |

- **A/B 方法（诚实说明）**：本轮系统负载明显高于 R21 测量窗口（R21 时 readall 40k 1.37–1.45s；本轮基线与优化版同窗口均 1.6s 左右；4k 0.25–0.26s）。为排除负载漂移：保存优化版 `lower.rs` → `git checkout` 回 R21 版 → `cargo build -p lanc` → 6×40k + 5×4k + 阶段；恢复优化版 → 重新 build → 同样测量；两轮紧邻。**结论：MIR 规模/局部/语句显著下降（−14%～−25%）、lower body 插桩 −16%；但 readall 端到端仅 ≈−1–2%（噪声内），不宣称大幅提速**。
- **阶段（单次，仅参考；两轮负载不同）**：基线 run：parse 0.277、resolve 累计 0.574（段 0.297）、check 0.691（段 0.117）、lower 1.006（**段 0.315**）、verify1 1.224（段 0.218）、borrow 1.325（0.101）、moves 1.510（段 0.185）、dce 1.560（0.050）、verify2 1.562；优化 run：parse 0.264、resolve 0.517（段 0.253）、check 0.611（段 0.094）、lower 0.854（**段 0.243**）、verify1 1.038（段 0.184）、borrow 1.094（0.056）、moves 1.246（段 0.152）、dce 1.289（0.043）、verify2 1.290。**两轮全段不同比例（整体负载差异）→ 不能把 0.315→0.243 归因于本轮**；以 A/B 总耗时与插桩同轮对比为准。
- **下一步候选（如实）**：lower body 现 191ms（插桩）/≈0.22–0.24s（干净）：`new_local` 30ms（120k×~250ns：`name.to_string()` + 10 表 push——名字驻留/位打包）、`rhs` 110ms（每 add 2 临时 + 4 语句 + 1 分支；`t=Binary` 与 `OverflowFlag` 两次运算（LLVM add + sadd.with.overflow）= 语义要求）、`post` 21ms、`other` 20ms（tail/return）；readall 其余段：parse 0.24–0.28（lex 0.12 + parser 0.10）、resolve 0.22–0.28、verify1 0.16–0.22、moves 0.15–0.19；或转 GAP-03（FnOnce/`&mut` match/`if let` 绑定）、GAP-07、GL-11c（HashMap 其他键值/`Entry`/`for`、`vec_try_with_capacity`、std/async/TLS/threads）、GAP-28（const 泛型/位域/`const fn` 长度）。

## 4. 测试 / 门 / 提交（回填）
- 测试数：1745 → **1747**；`l-mir/tests/lower.rs` 19→21；诊断码 **102**；内建名 **32 行**；文法 69/95/17；bins 129。
- H3（B4-R1 后）：10k-fn 1.48s/143.2MB；10k-fields 0.28s/4.6MB；100k-lines 2.08s/252.5MB；200-deep 0.29s exit1；many-blocks-4k 0.57s/6.9MB；H3 STRESS PASSED。
- precheck（D91 P0 轮：1 次通过）——2026-12-22 12:40:33–12:47:33（≈419.6s；开跑 HEAD `342062b2`（= B4 重置 `abc64eb6` + Lead 1.x/Android/状态行清理文档提交，仅 docs；代码基线 = R21 `cc359043`/`27afe491`）；`CARGO_INCREMENTAL=0`）：musl 0、crates 0、lanc 定向 0（71 行/**1106** passed/0 failed/1 ignored：`l-mir/lower` **21**、`l-mir/verify` 26、`l-frontend/lexer` 23、`l-hir` 等 crates、`cli` 65、`move_borrow` 3、`init_flow` 11、`checks` 384/1 ignored、`dap` 107 等；未含 conformance 15）、clippy 0、fmt 0、evidence-counts 0（`EVIDENCE COUNTS OK`）。
- **官方门尝试 1 通过（2026-12-22 12:47:33–13:02:47，≈914.2s；exit 0 / 1747 passed / 0 failed / 6 ignored / 146 行 / `QUALITY GATE PASSED` / 门后孤儿 0）**；fmt 0、clippy 0、Linux musl 过；QEMU boot smoke + H1 fuzz；`l-mir/lower` **21**、`l-mir/verify` 26、`l-frontend/lexer` 23、`cli` 65、`move_borrow` 3、`init_flow` 11、`closure_owned_capture` 7、`const_strings` 18、`checks` 384/1 ignored、`box_heap` 7、`box_field_move` 6、`borrow_soundness` 44、`replace_swap` 4、`for_borrow` 4、`array_elem_flags` 14、`array_init` 2、`tuple_syntax` 6、`tuple_struct` 2、`real_bench` 5、`miscompile_probes` 8、`conformance` 15（完整）、`grammar_contract` 5、`nll` 2、`dap` 107 等；`evidence counts` 门内 `EVIDENCE COUNTS OK`。**门期间 Lead 文档提交（诚实说明）**：开跑 HEAD `342062b2`（Lead 于 precheck 前提交：1.x 标签/Android/JNI 残留示例清理、D103 同步、状态行改为指向 HANDOFF/台账）；**门期间（12:40–13:02）无任何新提交**（`git log 342062b2..HEAD` 空）；Lead 提交 `342062b2` 仅 docs（`crates`/`scripts`/`Cargo.*` 零改动）→ 门所测代码/测试树 = 当前代码/测试树；最终 HEAD `342062b2`（门后主线 B4-R1 提交紧随）。**P-51**：门前后代码/测试无变化 → 无需 P-51 重跑；**最终 1747 = 门 1747 + 0**（R21 1745 + `l-mir/lower` 19→21）。**D91 实测**：precheck 1 次通过 + 门 1 次；无失败/flake；门 914.2s（~15.2min）。
- **P-51**：门前后代码/测试无变化（Lead 门前的 `342062b2` 仅 docs；门期间无提交）→ 无需 P-51 重跑；见上。
- 最终：**1747 = 门 1747 + 0**（R21 1745 + `l-mir/lower` 19→21）；**提交**：**`0f19c1d7`**（`crates/l-mir/src/lower.rs`、`crates/l-mir/tests/lower.rs` 19→21、B4-R1 证据、P-131、21 §364、22 GAP-25、17 编译器正确性行、三环 GAP-25 行、B4 台账、`evidence-counts.json`（tests 1751））+ 状态提交（HANDOFF/待修/manifest/audit addendum）；**门后孤儿 0**；**下一轮 B4-R2 自动开始**（里程碑：B4 每 2 轮/里程碑全量；R1 = P0 全量门已跑；R2 按 D91 非 P0 轮可 precheck+定向，或若 P0 则全量）。

## 5. 边界（如实）与后续
- **本轮范围**：`crates/l-mir/src/lower.rs`（`lower_checked_arith` 临时复用+统一；`lower_body` 容量预留；`unmark_place`/`mark_place_initialized`/Assign `target_needs_drop`/`same_place` 快速路径）；`crates/l-mir/tests/lower.rs` +2；其余零改动。
- **未做/边界**：`new_local` 的 `name.to_string()`/10 表 push 未再优化（留待名字驻留/位打包）；`Binary` 结果 + `OverflowFlag` 两次运算未合并（MIR 语义需值+溢出位）；`emit`/`StorageLive` 逐条 push 未批量化；`lower_expr` 其它语句形状（if/while/match/调用/聚合）未测；其它段（parse 0.24–0.28、resolve 0.22–0.28、verify1 0.16–0.22、moves 0.15–0.19）未动；readall 仍合成最坏例（320k→240k? 局部：`let` 40k+`sum`+40k 结果 t+40k flag+ret = 120k+? 实测 120,005；块 40k）；单机 Windows debug；未 release/Linux/夜间 `-Hours 8`/多机/parser 等价/`entry_alloca` 全槽类；未做 sanitizer/内存峰值（容量预留会略增瞬时容量：10 表 × est_locals；readall 40k 估算 160k×~62B ≈10MB，实际 120k×~62B≈7.5MB——未量 RSS）。
- 仍缺（D90/D103 全部 1.0）：GAP-25 余项（readall 继续：parse/lexer、lower 余项、resolve、verify1、moves、check、临时槽生命周期、liveness transfer 稀疏/持久；夜间 `-Hours 8`、Linux 宿主全量、多机/RSS、parser 形式等价、`entry_alloca` 全槽类、H2 长期）；GAP-03 余项（**FnOnce**、方法 auto-mutation 余项、`*r` 引用 T/更广自别名、自定义迭代器、`&mut` match/`if let` 绑定、线程/锁/SMP/litmus、泛型 move/`Vec` 元素级 move、Drop trait、条件分支流敏感、`Shared` 引用 T）；GAP-07 余项（映射/权限/页表校验、`cap_revoke_all(domain)`、`validate`/EFAULT、TOCTOU、页表隔离/CR3、CoW/在途 DMA、MMIO 解映射、跨包域、syscall 边界等）；GL-11c 余项（HashMap 其他键值/`Entry`/`for`、`vec_try_with_capacity`、std/async/TLS/threads、allocator/Region/PlatformSpec）；GAP-28 余项（位域 OQ-U-05、const 泛型 OQ-U-06、`const fn` 长度位置、枚举内指针载荷、const 指针/函数指针组合）；GL-04f/GAP-19 余项（`if let`/`while let`/`let ... else` 等）；GL-11a/b/d/f–k、GL-08/09/10、手册/dogfood/契约、COMMON-01；以及 D103 纳入 1.0 的其他线路/产品线（主线核心完成后按 D72 阶段推进）。
- **GAP-25 仍 🟡**（B3 十二刀 + B4-R1；readall 40k 在本轮负载下 1.59–1.72s，同窗口 A/B 仅 ≈−1–2%）；GAP-03、GL-11c/GAP-30、GAP-07、GAP-28、GAP-19/GL-04f 仍 🟡；Gate-L 未过、无发布；诊断码 **102**；测试 **1747**；bins **129**；文法 69/95/17。
- **落点/经验**：① **先插桩按语句/子阶段拆**（`MAN_LOWER_PROFILE3`：let/assign(rhs/post)/other + new_local 计时 + locals/emit_stmts 计数）——readall 40k lower 227ms 里 `new_local` 42ms/160k、assign rhs 120ms、post 25ms、let 39ms；② **溢出检查的 bool 临时可复用**：`ok = not flag` 的 `ok` 与 `flag` 生命周期不重叠 → 写回 `flag` 并 `switch flag`，每处省 1 局部 + 2 语句（readall −40k 局部/−80k 语句），MIR 行数 −14%；③ **纯标量赋值路径的空转**：`unmark_place`（moved 空）、`mark_place_initialized`（无动态形状/字段 flag 的已初始化整根）、非 Use RHS 的 `dyn_match`、重复 `place_needs_drop`——用前置条件短路，等价且省 HashMap/`move_key`；④ **预留容量**（按 `stmts` 估局部/块/入口块语句）消除 520k 语句 push 的反复 realloc；⑤ **诚实 A/B**：系统负载会漂 ±20%（本轮基线 1.64s vs R21 1.41s），跨时对比不可信 → 同窗口切 `lower.rs` 重编两版各 6 次；结论 MIR/局部显著下降但端到端仅 1–2%——写清楚、不夸大；⑥ 新测试钉「同一 bool 临时」「StorageLive/Dead 配平 122/121」「每 add 2 局部、无 drop/flag/bitxor」；⑦ 下轮候选：`new_local`（名字驻留/位打包）或 parse/resolve/verify1/moves，或转功能缺口（FnOnce、`if let`、GL-11c）。

## 6. 备注
- 同轮只动 `crates/l-mir/src/lower.rs`、`crates/l-mir/tests/lower.rs`（+2 测试）；B4 重置/台账/HANDOFF/待修/manifest 见 `abc64eb6`；未改 Lead 文档/Android 清理；D93–D103 核对遗留仍待 Lead/用户处置（`docs/l9.5/design-docs-reconcile-2026-12-22.md`）。
