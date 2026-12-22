# GAP-25 P0：resolve 作用域/名字解析快路径——`declare` 单次 `entry`（旧 `contains_key`+`insert` 两次哈希）、跳过缺省 `local_hints`（旧每 `let` 一次 `String clone`+`HashMap insert`）、作用域/`read_locals`/`declared`/HIR 语句表按块预留、`lookup_scoped`/`lookup` 手写逆序循环、无闭包快路径——**MIR 逐字节不变**（readall 4k：72,057 行两版相同）；**同窗口交错 A/B（15 对）**：readall 40k 中位 **1.68–1.80→1.57–1.73s**、配对中位差 **−0.07s（≈−4%）**、13/15 对更快；4k ≈ 中性；`l-hir/tests/resolve.rs` 20→22；测试 1747→1749

> 台账：**B4** `docs/l9.5/mainline-40-rounds-2026-12-22-b4.md` R2；起点 HEAD `30b947d8`（= B4-R1 收口 `10600767` + Lead `30b947d8`（派出并行 AI docs）；代码基线 = R21 `cc359043`/`27afe491` + B4-R1 `0f19c1d7`）。
> 性质：**GAP-25（P0 编译器正确性/性能）**。B4-R2 继续 readall 40k 段：parse(lex+parser)≈0.24–0.30、**resolve 0.22–0.36**、lower 0.20–0.24、verify1 0.16–0.22、moves 0.15–0.19、check 0.08–0.12；本轮选 **resolve**。
> **临时插桩**（`MAN_RESOLVE_PROFILE=1`，**已移除**；readall 40k，含计时开销）：`run` 分段 pre-register 0、register+statics 16.9ms、**fn-bodies 328.2ms**、impls 16.7ms、tail 16.0ms；total 394.0ms；`lookup_scoped` **53ms × 120,001**（`lookup` 0 次）；stmt：`let=127ms×40,001`、`assign=128ms×40,000`、other 0；block=296ms×3；fn=312ms×2。
> - 归因：① 120k 次 `lookup_scoped`（每次 `assign` 3 次：LHS `sum` + RHS `sum`/`v_i`；`let` 0 次）走 `enumerate().rev().find_map(闭包)` + `HashMap<String, LocalId>::get`（SipHash + 探测）；② `declare` 每 `let` 先 `contains_key` 再 `insert`（2 次哈希/探测）+ `name.to_string()`；③ `local_hints.insert(name.clone(), ...)` 每 `let` 一次（40k String 分配 + 40k 项 HashMap 增长），而它只被闭包 `&mut self` 自动判写消费、判定为 `h.mutable && !h.is_ref`——缺省不存在与 `{mutable:false,is_ref:false}` 等价；④ 作用域 `HashMap`（main 块 80k 项）逐次扩容/rehash、`read_locals`（40k）/`declared`（40k）/HIR `stmts`（80k）未预留；⑤ `resolve_path_ctx` 命中局部后每次还查 `closure_floor`/`capture_stack`（readall 无闭包，恒空）。

## 1. 实现（`crates/l-hir/src/resolve.rs` 单文件；+2 测试；其余零改动）

1. **`declare` 单次 `entry`**：`match scope.entry(name.to_string()) { Occupied(_) => already=true, Vacant(v) => { v.insert(id); } }`；重名仍 `E-RESOLVE-DUPLICATE`（保留首个、不覆盖），空作用域仍不登记。旧：`contains_key`（哈希#1）+ `insert`（哈希#2）。
2. **跳过缺省 `local_hints`**：`let` 仅在 `mutable || hint_is_ref` 时 `insert`（旧：每次 `let` 都 `String clone` + `insert`）；消费者 `walk_expr_muts` 仅 `if let Some(h) = hints.get(root) { if h.mutable && !h.is_ref { out.insert(root) } }` → 缺省等价；参数/`for` 变量的 hint 仍按旧登记。
3. **块级容量预留**（`resolve_block`）：`scope.reserve(block.stmts.len()+4)`、`read_locals.reserve(...)`、`declared.reserve(...)`、`stmts = Vec::with_capacity(block.stmts.len()+4)`。
4. **`lookup_scoped`/`lookup` 手写逆序循环**（`while i > 0 { i -= 1; if let Some(&id) = self.scopes[i].get(name) { ... } }`），语义同旧（由内向外首个命中）。
5. **`resolve_path_ctx` 无闭包快路径**：`lookup_scoped` 命中后若 `capture_stack.is_empty()`（readall 全部 120k 查找；无闭包）→ `counts_as_read` 时登记 `read_locals`，直接 `HirExprKind::Local(local)`；闭包分支（`closure_floor`/`capture_stack`/`ensure_capture`/by-mut shadow）保持原样。
6. **未改**：AST/HIR 形状、MIR（逐字节不变）、诊断/警告文本、闭包捕获算法、类型降级、`check`/`lower`/其它 crate；诊断码 **102**。

## 2. 正确性

- **MIR 等价**：`--emit-mir readall4k` base vs opt **逐字节相同**（72,057 行；MIR 只依赖 HIR 形状，resolve 优化不改 HIR 语义）——最硬的等价证据。
- **语义等价**：`declare` 重名/遮蔽/空作用域路径逐条对照（旧 `contains_key`→已存在则报错不插入；新 `entry` Occupied=同；Vacant=旧未存在→插入）；`local_hints` 缺省与旧缺省在唯一消费者处等价（且有测试+checker 探针）；`lookup*` 逆序首命中同旧；`resolve_path_ctx` 只有 `capture_stack` 空时走快路径（无闭包时旧路径的 `closure_floor.last()` 必 `None` → 后续 by-mut shadow 检查必 false → 只插 `read_locals` 并返回 `Local`）；容量预留仅 `reserve`。
- **测试**（`crates/l-hir/tests/resolve.rs` 20→**22**；测试 1747→**1749**；bins 129）：
  - 新 `scope_reserve_entry_declare_and_default_hint_skip_keep_semantics`：60 个 `let`、只读偶数 → **30** 个 `W-UNUSED-VARIABLE`（奇数 `v_i` 各一、偶数与 `sum` 不报）；重名仍 `E-RESOLVE-DUPLICATE`；`_x` 不报；内层遮蔽仍 `ok`。
  - 新 `mut_let_hint_still_triggers_mut_capture_and_default_hint_skip_is_safe`：`let mut c = C(0)` + 闭包 `c.inc()`（方法仅 `&mut self`）→ 闭包体接收者为 `Unary{Deref}`（按 `&mut` 捕获）；`let c`（非 mut）→ 接收者为普通 `Local`（不自动判写）。checker 探针确认：`let mut c` `--check` exit 0；`let c` → `E-TYPE-MISMATCH`「`&mut self` 方法 `inc` 要求接收者可写（`let mut`）」。
  - 既有 20 项全过（22/22）；`cargo test -p l-hir` 全过；回归：crates 6 个 + lanc 29 定向（71 行/**1108** passed/0 failed/1 ignored）；`evidence-counts -Update` 见 §4；H3 通过；全量门 + 完整 conformance。

## 3. 性能证据（诚实）

**同窗口交错 A/B**：保存优化版 → `git checkout` 回基线 `resolve.rs` → build → 存 `lanc_base.exe`；恢复优化版 → build → 存 `lanc_opt.exe`；**交替**跑 base/opt（每轮各一次，减少负载漂移）。

| 批次 | baseline 40k（s） | optimized 40k（s） |
|---|---|---|
| 配对 1–5（首对冷启动弃） | 1.67 / 1.80 / 1.88 / 1.87 / 1.71 | 1.59 / 1.79 / 1.73 / 1.62 / 1.74 |
| 配对 6–15 | 1.89 / 1.64 / 1.58 / 1.77 / 1.75 / 1.70 / 1.62 / 1.58 / 1.66 / 1.72 | 1.50 / 1.56 / 1.51 / 1.57 / 1.80 / 1.61 / 1.58 / 1.53 / 1.73 / 1.52 |

- 配对差（opt−base，15 对）：−0.39 −0.08 −0.07 −0.20 +0.05 −0.09 −0.04 −0.05 +0.07 −0.20（另批1：−0.08 −0.01 −0.15 −0.25 +0.03；首对冷启动 +0.92 不计）→ **13/15 对更快，配对中位差 −0.07s**；两批中位：base 1.80 / 1.68 → opt 1.73 / 1.57；min：base 1.67 / 1.58 → opt 1.59 / 1.50 → **≈−4%（约 −0.07s）**。
- 4k（5 对交错）：base 0.25 0.24 0.25 0.26 0.27；opt 0.25 0.24 0.25 0.25 0.29 → **≈中性**（小块作用域小，预留/省哈希收益 ~1–2ms 落在噪声内）。
- **阶段（单次，负载差异大仅参考）**：基线 run：parse 0.315、resolve 累计 0.677（**段 0.362**）、check 0.823、lower 1.110、verify1 1.322、moves 1.574、dce 1.626；优化 run：parse 0.302、resolve 0.514（**段 0.212**）、check 0.616、lower 0.875、verify1 1.085、moves 1.308、dce 1.357。本轮窗口系统负载波动大（40k 单次 1.49–1.89s）；**以交错 A/B 为准**；resolve 段下降与配对总差一致（≈−0.07–0.10s），不宣称更多。
- 插桩同轮：`lookup_scoped` 120k 次、`let`/`assign` 各 40k；实现后未再插桩（避免计时器开销混淆）；H3：10k-fn 1.62s/143.4MB、10k-fields 0.31s/9.5MB、100k-lines 2.29s/258.2MB、200-deep 0.30s、many-blocks-4k 0.60s、**H3 STRESS PASSED**。
- **结论**：`declare`/`lookup_scoped`/hint/预留/快路径带来 **resolve 段 ≈−0.07–0.10s、端到端 ≈−4%（readall 40k）**；MIR 逐字节不变；4k 中性。

## 4. 测试 / 门 / 提交（回填）
- 测试数：1747 → **1749**；`l-hir/tests/resolve.rs` 20→22；诊断码 **102**；内建名 32 行；文法 69/95/17；bins 129。
- precheck（D91 P0 轮：1 次通过）——2026-12-22 13:22:18–13:30:06（≈468.5s；开跑 HEAD `7a4fc56e` = B4-R1 收口 `10600767` + Lead/并行 AI 文档与只读校验脚本提交（`crates/` 零改动；`scripts/contract-*`/`manual-*`/`verify-*` 8 个只读脚本）；`CARGO_INCREMENTAL=0`）：musl 0、crates 0（`l-hir` 全过：resolve 22/22）、lanc 定向 0（71 行/**1108** passed/0 failed/1 ignored：`l-hir` resolve 22、`l-mir/lower` 21、`l-mir/verify` 26、`l-frontend/lexer` 23、`cli` 65、`move_borrow` 3、`init_flow` 11、`checks` 384/1 ignored、`dap` 107 等；未含 conformance 15）、clippy 0、fmt 0、evidence-counts 0（`EVIDENCE COUNTS OK`）。
- **官方门尝试 1 通过（2026-12-22 13:30:06–13:45:20，≈913.2s；exit 0 / 1749 passed / 0 failed / 6 ignored / 146 行 / `QUALITY GATE PASSED` / 门后孤儿 0）**；fmt 0、clippy 0、Linux musl 过；QEMU boot smoke + H1 fuzz；`l-hir` resolve 22、`l-mir/lower` 21、`l-mir/verify` 26、`l-frontend/lexer` 23、`cli` 65、`move_borrow` 3、`init_flow` 11、`closure_owned_capture` 7、`const_strings` 18、`checks` 384/1 ignored、`box_heap` 7、`box_field_move` 6、`borrow_soundness` 44、`replace_swap` 4、`for_borrow` 4、`array_elem_flags` 14、`array_init` 2、`tuple_syntax` 6、`tuple_struct` 2、`real_bench` 5、`miscompile_probes` 8、`conformance` 15（完整）、`grammar_contract` 5、`nll` 2、`dap` 107 等；`evidence counts` 门内 `EVIDENCE COUNTS OK`。**门期间 Lead 文档提交（诚实说明）**：开跑 HEAD `7a4fc56e`；门中（13:30–13:45）Lead 提交 `480a2aec`（AGENTS/HANDOFF/待修/规划/环境审计 docs：放行修复 AI F-01..F-04、Linux 全量走 GH Actions+主线 spike、独立评审、CI 增项）——**仅 docs/规则/规划**；`git diff 7a4fc56e..HEAD -- crates scripts Cargo.toml Cargo.lock` **为空**（代码/测试/脚本/构建输入零改动）→ 门所测代码/测试树 = 当前树；最终 HEAD `480a2aec`（门后主线 B4-R2 提交紧随）。**P-51**：门前后代码/测试/脚本无变化 → 无需 P-51 重跑；**最终 1749 = 门 1749 + 0**（R1 1747 + `l-hir` resolve 20→22）。**D91 实测**：precheck 1 次通过 + 门 1 次；无失败/flake；门 913.2s（~15.2min）。
- **P-51**：门前后代码/测试/脚本无变化（门中 Lead `480a2aec` 仅 docs/规则/规划）→ 无需 P-51 重跑；见上。
- 最终：**1749 = 门 1749 + 0**（R1 1747 + `l-hir` resolve 20→22）；**提交**：**`a76930d7`**（`crates/l-hir/src/resolve.rs`、`crates/l-hir/tests/resolve.rs` 20→22、B4-R2 证据、P-132、21 §365、22 GAP-25、17 编译器正确性行、三环 GAP-25 行、B4 台账、`evidence-counts.json`（tests 1753））+ 状态提交（HANDOFF/待修/manifest）；**门后孤儿 0**；下一轮 B4-R3 自动开始。

## 5. 边界（如实）与后续
- **本轮范围**：`crates/l-hir/src/resolve.rs`（`declare` 单次 entry；`lookup_scoped`/`lookup` 逆序循环；`resolve_block` 容量预留；`resolve_path_ctx` 无闭包快路径；`let` 跳过缺省 `local_hints`）；`crates/l-hir/tests/resolve.rs` +2；MIR/其它 crate 零改动。
- **未做/边界**：resolve 仍在 readall 40k 占 ≈0.20–0.25s：`scopes` 仍是 `HashMap<String, LocalId>`（SipHash；未换 FxHash——避免对抗性输入哈希洪泛风险，留给评估）；`declare` 仍有 `name.to_string()` 分配；`name.clone()` 在 `HirStmt::Let`/`declared` 仍存 2 份（名字驻留/`Rc<str>` 未做）；`lookup_scoped` 仍每次哈希短名；`local_hints` 仍为 `HashMap<String, _>`（`let mut`/引用少）；`resolve_fn`/`run` 的 register/impls/tail 固定成本（本轮插桩各 ~16–17ms，未深挖）；`check`/`lower`/`verify1`/`moves`/`dce` 未动；readall 仍合成最坏例；单机 Windows debug；未 release/Linux/夜间 `-Hours 8`/多机/parser 等价/`entry_alloca` 全槽类；未做 sanitizer。
- 仍缺（D90/D103 全部 1.0）：GAP-25 余项（readall 继续：resolve 余项、parse/lexer、lower 余项、verify1、moves、check、liveness 稀疏/持久；夜间 `-Hours 8`、Linux 宿主全量、多机/RSS、parser 形式等价、`entry_alloca` 全槽类、H2 长期）；GAP-03 余项（**FnOnce**、方法 auto-mutation 余项、`*r` 引用 T/更广自别名、自定义迭代器、`&mut` match/`if let` 绑定、线程/锁/SMP/litmus、泛型 move/`Vec` 元素级 move、Drop trait、条件分支流敏感、`Shared` 引用 T）；GAP-07 余项；GL-11c 余项（HashMap 其他键值/`Entry`/`for`、`vec_try_with_capacity`、std/async/TLS/threads、allocator/Region/PlatformSpec）；GAP-28 余项（位域 OQ-U-05、const 泛型 OQ-U-06、`const fn` 长度位置、枚举内指针载荷、const 指针/函数指针组合）；GL-04f/GAP-19 余项（`if let`/`while let`/`let ... else` 等）；GL-11a/b/d/f–k、GL-08/09/10、手册/dogfood/契约、COMMON-01；以及 D103 纳入 1.0 的其他线路/产品线（主线核心完成后按 D72 阶段推进）。
- **GAP-25 仍 🟡**（B3 十二刀 + B4-R1 lower + B4-R2 resolve）；GAP-03、GL-11c/GAP-30、GAP-07、GAP-28、GAP-19/GL-04f 仍 🟡；Gate-L 未过、无发布；诊断码 **102**；测试 **1749**；bins **129**。
- **落点/经验**：① resolve 插桩按段（fn-bodies 328ms 主导）/语句（let 127、assign 128）/查找（`lookup_scoped` 53ms×120k）——先量再改；② `declare` 的 `contains_key`+`insert` 是每 let 两次哈希 → 合并 `entry`；③ `local_hints` 缺省可跳过（消费者判定 `mutable && !is_ref`，缺省等价）→ 省 40k alloc+insert；④ 按块预留 scope/read_locals/declared/HIR stmts；⑤ `resolve_path_ctx` 无闭包快路径；⑥ **MIR 逐字节不变**是 resolve/前端优化的强等价证据；⑦ 交错 A/B（base/opt 交替）抗负载漂移——本轮负载 ±20%，仅 4% 收益必须交错测；⑧ 下轮候选：GAP-25 parse/verify1/moves、resolve 名字驻留/FxHash 评估，或转功能缺口（GAP-03 FnOnce/`&mut` match、GL-11c、GAP-28）。

## 6. 备注
- 同轮只动 `crates/l-hir/src/resolve.rs`、`crates/l-hir/tests/resolve.rs`（+2 测试）；B4 台账/HANDOFF/待修/manifest 见 R2 收口提交；**未改 Lead 文档/Android 清理**；D93–D103 核对遗留 `14` L1057 `android/` 1 行仍待 Lead/用户处置（主线未改）；并行 AI WIP（`docs/manual/**`、`docs/l9.5/gl-07-*`/`verify-*`、`scripts/contract-*`/`verify-*`、`规划清单/Man并行AI分工与协作.md`）未 add/未动。
