# GAP-25 P0：**活跃性空 `out` 的 O(1) 快速路径**（去掉稠密位集末尾 chunk 扫描 ≈228ms；loop 347→125ms、liveness 329→131ms）+ **分块宽度 64→256 字**（79→20 chunk；transfer 120→94ms）——readall 40k `--check` 2.55–2.57s → **2.34–2.39s**（≈1.09×；B3 起点 18.95s → **≈8.0×**）、verify1 段 0.405→**0.200s**、readall 4k **0.32s**；`l-mir/tests/verify.rs` 24→25；测试 1733→1734；H3 仍过

> 台账：**B3** `docs/l9.5/mainline-40-rounds-2026-12-21-b3.md` R14；起点 HEAD `1e74a391`（B3-R13 收口）。
> 性质：**GAP-25（P0 编译器正确性/性能）**——B3-R13 后 readall 40k 2.55–2.57s（累计 phase：parse 0.199、check 0.287、lower 0.726（段 0.439）、verify1 1.131（**段 0.405**）、borrow 1.214（0.083）、moves 1.612（0.398）、dce 1.928（0.316）、verify2 1.932（0.004））。临时插桩（`MAN_VERIFY_PROFILE`/`[lprof]`，已移除）：`verify_fn` 425ms = **liveness 329ms** + 验证循环 ~96ms；liveness 细分：n=40004、nc=79、CSR 7ms、**loop 347ms**、transfer 116ms（×40002）、prop 3ms、compare 0、union 0 → **loop − transfer − prop = 228ms 不在 transfer/传播里** → 定位到 `if live_is_empty(&out) { continue; }`：稠密位集**从末尾 chunk 扫到最后一个非零**；readall 活跃 `v_i` 在低位 chunk（0..9）、临时槽在高位，大量块末尾是空 chunk → 每次 79×64 字 ≈ 5k 字读 × 4 万块 ≈ **2 亿次读**。本轮：① 空 out 快速跳过改 O(1) `Rc::ptr_eq(&out, &empty)`（并移除 `live_is_empty`）；② 分块宽 64→256 字（readall 79→20 chunk；实测 64/256/512 对比取 256）。**语义不变**（同一 may-live 最小不动点）。**编译器轮（P0）→ D91 全量门 + 完整 conformance**。
> 诊断码仍 **102**（零新码）；内建名仍 **32 行**；**测试 1733 → 1734（+1：`l-mir/tests/verify.rs` 24→25）**；bins 仍 129；文法仍 69/95/17。

## 1. 背景（R13 后：verify1 段 0.405s 里 liveness 329ms；228ms 花在「空集扫描」）

- R13 后 readall 40k：2.55–2.57s；段：parse 0.199 / check 0.287 / **lower 0.439** / **verify1 0.405** / borrow 0.083 / **moves 0.403** / **dce 0.322** / verify2 0.003（累计 phase 打印：`verify1 1.131` = lower 0.726 + 0.405）。
- 临时插桩（`MAN_VERIFY_PROFILE`；**已移除**）：
  - `verify_fn` 425ms = **liveness 329ms** + 循环 ~96ms；
  - liveness：`n=40004 nc=79 csr=7ms loop=347ms transfer=116ms(x40002) prop=3ms compare=0 union=0`；
  - loop 347ms 中 transfer（116）与传播（3）只占 119ms → **228ms 在循环其余部分**：`if live_is_empty(&out) { continue; }`。
- 原因：`live_is_empty` 对 `Rc<Vec<Rc<LiveChunk>>>` **从末尾 chunk 反向扫**，直到找到非零；readall 每块 `out` 的活跃 `v_i` 在低位 chunk（0..9）、临时槽在高位 chunk（~70+）；多数块末尾 60+ chunk 全零 → 每块 ~5k 字读取 × 4 万块 ≈ 2 亿次；实测 **228ms**。
- 另外 transfer 116ms（每块 2.9µs）：每 transfer 克隆 `chunks: Vec<Rc<LiveChunk>>`（79 个 Rc inc/dec + 1.3KB Vec 分配）+ 1–2 个 chunk 拷贝/分配 + `Rc::new`；chunk 数 79 偏多 → 加宽 chunk 减少 Rc/向量开销。

## 2. 实现（B3-R14；`crates/l-mir/src/verify.rs` 单文件）

1. **空 `out` O(1) 快速路径**（`liveness` 主循环）：
   ```rust
   let out = transfer_shared(f, bi, &live_in[bi], &mut ops_scratch);
   if Rc::ptr_eq(&out, &empty) { continue; }   // 旧：if live_is_empty(&out) { continue; }（扫 79 chunk）
   ```
   - 语义：`out` 与 `empty` 同一份 ⇒ 空集 ⇒ 传播无贡献（`live_compare` 会得 `b_extra=false` → 不并入/不入队）→ 可 O(1) 跳过。
   - 空但**非共享**的 out（新建空稀疏/空稠密，如整块把 live_in 全 StorageDead）：照常进入传播——后继若 `live_in[si]` 与 `empty` 同一份 → 赋 `out`（空）并入队一次；否则 `live_compare` 得 `(a_extra, false)` → `!ob_has_extra` → 不并入、不入队；与旧「空集直接 continue」结果一致（见 §3）。
   - 删除已无调用方的 `live_is_empty`（避免 dead_code）。
2. **分块宽度 64→256 字**（`LIVE_CHUNK_WORDS: usize = 256`；`LIVE_CHUNK_BITS = 16384`）：
   - readall 40k：nc 79→**20**；每 transfer 克隆的 Rc 数 79→20；改动 chunk 拷贝 512B→2KB。
   - 实测对比（插桩版，同机同负载；`transfer`/`loop`/总耗时）：64 字 → transfer 120ms、loop 129ms、**2.42s**；128 字 → 95ms / 103ms / **2.37s**；**256 字 → 94ms / 103ms / 2.37s（取）**；512 字 → 131ms / 140ms / 2.44s（拷贝成本反超）。干净版（无插桩）**2.34–2.35s**。
   - 说明：小函数（≤16384 局部）仍 1 chunk；H3 复测见 §5（10k-fn/100k-lines 正常）。
3. **未改**：CSR 扁平边表/`has_pred`/lazy `global`（R10）、单遍队列 worklist（R10）、`ops_scratch`/`live_apply` 小 ops 就地合并（R11）、`live_compare`/`live_union` 的 Rc 相同 chunk 跳过（R5）、`global` 构建、sink 跳过、R9 代数覆盖表/验证循环、`transfer_shared` 语义、诊断码/文案。

## 3. 正确性（O(1) 空集快速路径与旧行为等价）

- 旧：`out` 为空（无论是否共享）→ `continue`（不进入后继循环）。
- 新：`out` 与 `empty` 同一份 → `continue`（同上，且 O(1)）。
- 新：`out` 为空但非共享 → 进入后继循环：
  - `si == 0`：跳过（入口 ⊥，不变）；
  - `Rc::ptr_eq(&out, &live_in[si])`：无法相等（非共享空 vs 其他）→ 继续；
  - `live_in[si]` 与 `empty` 同一份 → `live_in[si] = Rc::clone(&out)`（空，内容不变）；之后若 `succ_count[si] > 0 && !in_queue[si]` → 入队一次（其 transfer 在空 base 上若块内有 `StorageLive` 会产出非空 out 并传播——**与旧实现该块在初始队列里被处理一次的结果相同**；若它此前已被处理过且 live_in 为 ⊥，结果亦同；若 `live_in[si]` 是空非共享或后续比较：`live_compare(a=空, b=空)` → `(false,false)` → `!ob_has_extra` → continue，不并入、不入队——空集合并集仍空，不会改变任何活跃集合）；
  - 空 out 不会增大任何 `live_in`；队列单调（`live_in` 只按并集增长；空集不增长）；空非共享 out 只可能把「共享空」替换成「等价空 Rc」并使对应块至多入队一次；循环/回边上空 vs 空比较即停（`b` 无额外位）。结论：最小不动点与旧实现相同；额外工作有界（≤ 一次空集赋值/块）。
- 测试：新 `liveness_empty_transfer_output_clears_successor`（bb0 StorageLive `_1,_2` → bb1 StorageDead `_1,_2`（kill 全部 → out 为空非共享）→ bb2 `StorageDead _2` + `return _1`）：断言 `E-MIR-DEAD-NOT-LIVE` 与 `E-MIR-NOT-LIVE` 都在（空 out 传播后后继 live_in 为空；若空 out 被误当「无变化」跳过或误并入会漏报/误报）；既有 24 个 verify 测试全过（含 R10 入口 ⊥/不可达块 global、R5/R6/R9 等）；回归 71 行/1093 passed/0 failed/1 ignored。
- 加宽 chunk 只改 `LIVE_CHUNK_WORDS/BITS`（常量；所有位/块运算用常量，越界 `ci < nc` 逻辑不变）；`global` 的 `gmasks` 用 256 字 `LiveChunk` 构建一致。

## 4. 性能证据（readall；单机 Windows debug；`--check`）

| 场景 | B3 起点 | B3-R9 | B3-R10 | B3-R11 | **B3-R14** | 相对 B3 起点 |
|---|---|---|---|---|---|---|
| readall 4k | 0.62s | 0.36s | 0.34s | 0.31s | **0.32s** | ≈1.9× |
| readall 40k | 18.95s | 3.32–3.52s | 2.93–2.94s | 2.52–2.60s | **2.34–2.39s** | **≈8.0×** |
| verify1 段（40k） | — | — | — | 0.405s | **0.200s** | — |
| liveness（插桩） | — | — | — | 329ms | **131ms**（去插桩后 verify1 段 0.200s） | — |

- readall 40k 实测（热态 3 次）：**2.39s / 2.34s / 2.37s**（中位 2.37；另有冷启动第 1 次 3.52s，不计）；readall 4k：**0.32s / 0.32s / 0.32s**；`--check` exit 0。
- readall 40k 累计阶段（`MAN_PHASE_TIME=1`，B3-R14）：parse 0.191、check 0.281、lower 0.717（**段 0.436**）、**verify1 0.917（段 0.200；R13 段 0.405）**、borrow 0.998（0.081）、moves 1.401（**0.403**）、dce 1.723（**0.322**）、verify2 1.726（0.003）。
- 归因：liveness 329→131ms（−198ms：空 out 扫描 −228ms + chunk 加宽 transfer −26ms，另有循环其他开销小幅变化）；verify1 段 0.405→0.200（−205ms）；readall 总耗时 −0.21s（≈−8%）。
- 剩余（如实）：verify1 段 0.200 ≈ liveness 131ms + 验证循环 ~65ms + 预检；**lower 0.436、moves 0.403、dce 0.322、check 0.281、parse 0.191** 是现在的大头；verify2 ≈0.003；下一步候选：lowering 临时槽/语句发射、moves/dce 扫描、check；readall 仍非「快」（2.3–2.4s）；合成最坏例 320k 局部/40k 块；单机 Windows debug；未做 release/Linux/夜间 `-Hours 8`/多机/parser 等价/`entry_alloca` 全槽类。
- H3（B3-R14 后；`scripts\stress-h3.ps1 -Scale 1.0`）：10k-fn 1.67s/180.9MB；10k-fields 0.23s/4.7MB；100k-lines 2.09s/259.8MB（预算 10s/2048MB）；200-deep 0.23s exit1；many-blocks-4k 0.45s/50.7MB；H3 STRESS PASSED（硬预算）。

## 5. 测试 / 门 / 提交（回填）
- 测试数：1733 → **1734**；`l-mir/tests/verify.rs` 24→25；诊断码 **102**；内建名 **32 行**；文法 69/95/17；bins 129。
- H3（B3-R14 后；`scripts\stress-h3.ps1 -Scale 1.0`）：10k-fn 1.67s/180.9MB；10k-fields 0.23s/4.7MB；100k-lines 2.09s/259.8MB（预算 10s/2048MB）；200-deep 0.23s exit1；many-blocks-4k 0.45s/50.7MB；H3 STRESS PASSED（硬预算）。
- precheck（D91 P0 轮：**尝试 2 通过**；尝试 1 失败于 clippy）——尝试 1：05:38:39–05:44:15（≈335.7s；开跑 HEAD `1e74a391`（B3-R13 收口）+B3-R14；`CARGO_INCREMENTAL=0`）：musl 0、crates 0、lanc 定向 0（71 行/**1093** passed/0 failed/1 ignored：`l-mir/verify` **25**、`method_receiver` 2、`closure_owned_capture` 7、`const_strings` 18、`checks` 384/1 ignored、`dap` 107 等；未含 conformance 15）、fmt 0、evcounts 0，**clippy 101**（`crates/l-mir/src/verify.rs:1671` 1 处 `doc list item without indentation`：chunk 宽注释的列表后未加空 `///`）→ 修（补 `///` 空行；`cargo clippy -p l-mir --all-targets -- -D warnings` 0）；尝试 2：05:44:30–05:50:24（≈353.8s；`CARGO_INCREMENTAL=0`）：musl 0、crates 0、lanc 定向 0（71 行/1093/0/1）、clippy 0、fmt 0、evidence-counts 0。
- **官方门尝试 1 通过（稳定树；2026-12-22 05:50:24–06:01:39，≈674.2s；开跑 HEAD `1e74a391`（B3-R13 收口；树含 B3-R14 未提交改动；D91 门中 → 窗内无提交 `1e74a391..HEAD` 空）**：**exit 0 / 1734 passed / 0 failed / 6 ignored / 146 行 / 674.2s / `QUALITY GATE PASSED` / 门后孤儿 0**；fmt 0、clippy 0、Linux musl 过；QEMU boot smoke + H1 fuzz；`l-mir/verify` **25**、`method_receiver` 2、`closure_owned_capture` 7、`const_strings` 18、`checks` 384/1 ignored、`box_heap` 7、`box_field_move` 6、`borrow_soundness` 44、`replace_swap` 4、`for_borrow` 4、`move_borrow` 2、`array_elem_flags` 14、`array_init` 2、`init_flow` 10、`tuple_syntax` 6、`tuple_struct` 2、`real_bench` 5、`conformance` 15（完整）、`grammar_contract` 5、`nll` 2、`cli` 64、`dap` 107 等；`evidence counts` 门内 `EVIDENCE COUNTS OK`。**P-51**：窗内无提交（`1e74a391..HEAD` 空）→ 无需 P-51 重跑（门即稳定树）；**最终 1734 = 门 1734 + 0**（R13 1733 + `l-mir/verify` +1）。**D91 实测**：precheck 2 次（1 失败 clippy → 修；2 通过）+ 门 1 次；最终门无失败/flake；门 674.2s（~11.2min）。
- **P-51**：窗内无提交（`1e74a391..HEAD` 空）→ 无需 P-51 重跑（门即稳定树）；见上。
- 最终：**1734 = 门 1734 + 0**；**提交**：**`94a9669a`**（`crates/l-mir/src/verify.rs` 空 out O(1) 快速路径 + chunk 宽 256、`crates/l-mir/tests/verify.rs` 24→25、`evidence-counts.json`（tests 1738）、B3-R14 证据、P-123、21 §356、22 GAP-25、17 编译器正确性行、三环 GL-09 GAP-25 行、B3 台账 + 状态提交）；**门后孤儿 0**；**下一轮 B3-R15 自动开始**。

## 6. 边界（如实）与后续
- **本轮范围**：`liveness` 空 `out` O(1) 快速路径（`Rc::ptr_eq(&out,&empty)`；删 `live_is_empty`）；`LIVE_CHUNK_WORDS` 64→256（16384 位/chunk）；新 verify 测试 1 个。
- **未做/边界**：transfer 仍 94–116ms（每块克隆 chunk 指针数组；稀疏活跃集/持久 chunk map 未做）；lower 0.436、moves 0.403、dce 0.322、check 0.281、parse 0.191 未动；readall 仍合成最坏例；版本/平台边界同上（单机 Windows debug；未 release/Linux/夜间 soak/多机/parser 等价/`entry_alloca` 全槽类；未做形式化）。
- 仍缺（D90 全部 1.0 必做）：GAP-25 余项（readall 继续：transfer 稀疏/持久、临时槽生命周期、moves/dce/lower；夜间 `stress-h3-soak.ps1 -Hours 8` 实跑归档、Linux 宿主原生全量、多机/RSS、parser 形式等价、`entry_alloca` 全槽类、H2 长期）；GAP-03 余项（FnOnce、方法 auto-mutation 余项（混名/按值 self/`&mut T` 引用语义）、`*r` 引用 T/更广自别名、自定义迭代器、`&mut` match/`if let` 绑定、线程/锁/SMP/litmus、泛型 move/`Vec` 元素级 move、Drop trait、条件分支流敏感、`Shared` 引用 T）；GAP-07 余项（映射/权限/页表校验、`cap_revoke_all(domain)`、`validate`/EFAULT、故障处理、TOCTOU、页表隔离/CR3、CoW/在途 DMA、MMIO 解映射、跨包域检查、syscall 边界自动转换等；注：`user_slice_addr`/重叠检测/32 位上限已由新批 R13/R37/R38 实现，22 行「仍缺」文本陈旧待清理）；GL-11c 余项（HashMap 其他键值/`Entry`/`for`/`try_with_capacity`、`Box<HashMap>` for/Entry、`vec_try_with_capacity`、std/async/TLS/threads、allocator/Region/PlatformSpec）；GAP-28 余项（位域/寄存器布局 OQ-U-05、const 泛型 OQ-U-06、`const fn` 长度位置、枚举内指针/函数指针载荷、闭包/条件函数指针初值、`const fn` 内 const 指针/函数指针调用、`const` 聚合里的指针）；GL-04f/GAP-19 余项（`if let`/`while let`/`let ... else` 等）；GL-11a/b/d/f–k、GL-08/09/10、手册/dogfood/契约、COMMON-01。
- **GAP-25 仍 🟡**（B3-R1/R5/R6/R9/R10/R11/R14 七刀：readall 40k 18.95→2.34–2.35s ≈8.0×；夜间 soak/Linux 宿主/多机/parser 等价/临时槽生命周期/verify1 继续仍在）；GAP-03、GL-11c/GAP-30、GAP-07、GAP-28、GAP-19/GL-04f 仍 🟡；Gate-L 未过、无发布；诊断码 **102**；测试 **1734**；bins **129**；文法 69/95/17。
- **落点/经验**：① **热循环里别放「从末尾扫到非零」的空集判断**：`live_is_empty` 对持久位集是 O(chunks×words) 最坏（readall 每块 ≈5k 字），放在 4 万块循环里 = 2 亿次读 ≈**228ms**（占 liveness 2/3、verify1 段一半）；`Rc::ptr_eq(&out,&empty)` 是 O(1) 且语义足够（空非共享 out 走传播也等价：空并集不变、compare 立即 `b_extra=false`）；**用插桩细分到「loop − transfer − prop」才发现不在 transfer 里**（否则容易继续优化 transfer）；② chunk 宽度有最优点：64→256 字减少 Rc/向量克隆（transfer 120→94ms），再宽（512 字）拷贝成本反超（131ms / 总 2.44s）——先量再定；③ 空非共享 out 的传播安全性：`live_in[si]` 为共享空才赋值并入队；非共享空与空比较 `(false,false)` 立刻停；不会循环；新增测试 `liveness_empty_transfer_output_clears_successor` 钉住「kill 全部 → 后继不 live → 两个诊断都在」；④ 清理：删除无调用方的 `live_is_empty` 防 `dead_code`（`-D warnings` 下会失败）；⑤ 累计 phase 打印是 mark 语义（`verify1 1.131` 是累计；**段 = 本次 − 上次**）——R11 曾把 1.146 当 verify 段，实际段 0.445（R14 起证据写明段值）；⑥ 冷启动第一次 `--check` 3.52s、后续 2.34–2.35s（首次磁盘/页缓存），证据取热态 3 次。

## 7. 备注
- 同轮只动 `crates/l-mir/src/verify.rs`（空 out 快速路径 + chunk 宽 256）与 `crates/l-mir/tests/verify.rs`（+1 测试）；lowering/borrow/DCE/codegen/诊断码/内建名零改动；未改 R10/R11/R9 的 worklist/CSR/scratch/覆盖表/`live_apply` 小路径。
