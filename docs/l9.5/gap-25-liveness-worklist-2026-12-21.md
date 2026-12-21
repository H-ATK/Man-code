# GAP-25 P0：MIR 验证器活跃性改为 worklist + 共享位集（`Rc<Vec<u64>>`）+ 稀疏覆盖表——readall 40k `--check` 18.95s → 10.4–10.9s（≈1.8×）、readall 4k 0.62s → 0.53–0.55s、H3 many-blocks-4k 1.17s → 0.90s；`l-mir/tests/verify.rs` 14→17；测试 1709→1712；H3 仍过

> 台账：**B3** `docs/l9.5/mainline-40-rounds-2026-12-21-b3.md` R1；起点 HEAD `a58ec9b1`（B3 重置提交；B2 终止于 R30 `1756b0e5`）。
> 性质：**GAP-25（P0 编译器正确性/性能）**——B2-R7 收口边界「readall 40k 仍 14.9s（liveness 不动点迭代/位集规模；未做 worklist/逆后序）」；本轮把 `crates/l-mir/src/verify.rs` 的活跃性不动点从「按块序 1..n 反复全扫 + 每前驱 clone+transfer + 验证循环每块 clone 整份位集」改为 **worklist + 共享位集（`Rc<Vec<u64>>`）+ HashMap 净操作 + 子集/超集快速判定 + 验证循环稀疏覆盖表**；并给 `lanc` 加 `MAN_PHASE_TIME=1` 阶段耗时开关（stderr，不影响正常输出/诊断），用于 GAP-25 性能证据。**语义不变**（may-live：某条到达路径 StorageLive 过且未 StorageDead；入口 ⊥；不可达块以 `global` 打底）；无 lowering/MIR/诊断码/行为变化。**codegen/编译器轮 → D91 全量门 + 完整 conformance**。
> 诊断码仍 **102**（零新码）；内建名仍 **32 行**；**测试 1709 → 1712（+3：`l-mir/tests/verify.rs` 14→17）**；bins 仍 128；文法仍 69/95/17。

## 1. 背景（GAP-25 余项：readall 40k 14.9s / liveness 不动点）

- B2-R7（`c625871`）已修 three 处 O(n²)（`is_drop_flag_local` 位图、borrow 无事实早退、verify 活跃性位集化），但 readall 40k 仍 **14.9s**（21 章 L4783 记录）；本轮复测（同机同负载）：readall 4k `--check` **0.62s**、readall 40k **18.95s**（负载偏高，历史 14.9s）。
- `verify.rs::liveness` 旧实现（B2-R7 位集版）：
  - 不动点 `loop { for bi in 1..n { acc = ∪_{p∈preds} transfer(p, live_in[p]) ; ... } }`——**按块序号**、每轮对**每个块**重新 `transfer`（每个前驱都 `clone` 一次 + `transfer` 再 `clone`）；
  - 验证循环每块 `let mut live = live_in[bi].clone()`——每块复制整份位集；
  - readall 40k：**320,010 个局部**（40k `v_i` + 280k 溢出检查临时槽，后者直到函数末才 StorageDead）→ 位集 **5001 字/块**、40,004 块 → 每轮全扫 = 40k × 5KB ≈ 200MB 位集运算；旧 bug 形态下 O(块²) 更糟。
- 本轮：worklist（`live_in`/`out` 变化才传播）+ 共享位集（链上后继 O(1) 共享前驱 `out`；空集/不可达 `global`/净变化 0 的 `transfer` 都共享同一份 `Rc`）+ 传播时「`live ⊆ out` 直接换共享 / `out ⊆ live` 跳过 / 仅交叉才 clone 合并」+ 无后继块不缓存/传播；验证循环用 `base`（共享只读）+ 稀疏覆盖表 `over: HashMap<u32,bool>`（块内 StorageLive/Dead 末次生效；`cur_live` 先查 over 再查 base）；`transfer` 净操作用 HashMap（末次生效）避免入口块数万 StorageLive 的 O(n²) 线性 find。

## 2. 实现（B3-R1）

- **`crates/l-mir/src/verify.rs`**：
  - `liveness(f) -> Vec<Rc<Vec<u64>>>`：worklist + `out` 缓存 + `Rc` 共享；`transfer_shared(f, bi, &Rc<Vec<u64>>)`：块内 live/dead 净操作（`HashMap<u32,bool>`，末次生效）；净效果 0 → 直接共享 `base`；否则 clone 一份应用；`cur_live`/`set_over`（稀疏覆盖表）；空集 `empty` / 不可达 `global` 共享。
  - 验证循环：`let base: &[u64] = live_in[bi].as_slice(); let mut over: HashMap<u32,bool> = HashMap::new();`——不再每块 clone 位集；`cur_live(base, &over, local)` / `set_over(&mut over, id, v)`。
  - 语义保持：入口块 0 固定 ⊥（回边不并入）；不可达块（无前驱）以 `global`（全函数 StorageLive 过的局部）打底；may-live 并集不动点（某路径 live 即算 live）；`StorageDead` 检查、`use before StorageLive`、`Drop` 目标、重复 `StorageLive`（块内 `block_live`）全部保留。
  - 删除旧 `transfer`/`transfer_in_place` 死代码；无 warning。
- **`crates/lanc/src/main.rs`**：`MAN_PHASE_TIME=1` 时在 stderr 打印阶段累计耗时 `[phase] resolve/parse/check/lower/verify1/borrow/moves/dce/verify2`（仅诊断开关；默认关闭，不影响 stdout/退出码/诊断）。
- **未改**：MIR/HIR/AST/parser/lowering/borrow/DCE/codegen/诊断码/内建名/运行时语义；`liveness` 的对外语义（may-live + 不可达 global）不变——`l-mir/tests/verify.rs` 既有 14 个验证器测试全过。

## 3. 测试（`crates/l-mir/tests/verify.rs` 14→17；测试 1709→1712；bins 128）

- **`liveness_worklist_handles_loop_back_edge_and_join`**：bb0 三局部 StorageLive → bb1 SwitchInt(0→bb3, else→bb2) → bb2 回边到 bb1（写 `_1 = _0`）→ bb3 读 `_0` 返回 `_1`；验证循环回边/join 迭代到不动点（may-live：`_0` 在 bb0 live，循环后 bb3 读合法）。若 worklist 不回边迭代，bb3 会把 `_0` 误判没 live → 报 `E-MIR-NOT-LIVE`。
- **`liveness_worklist_propagates_storage_dead_along_chain`**：bb0 `StorageLive(_0)` + `StorageDead(_0)` → bb1 → bb2 读 `_0` → 必须 `E-MIR-NOT-LIVE`（链式 kill 传播）。
- **`liveness_worklist_keeps_unreachable_global_seed_semantics`**：不可达 bb1 读「别处 StorageLive 过」的 `_0` → 允许（旧语义 global 打底）；读从未 StorageLive 的 `_1` → `E-MIR-NOT-LIVE`。
- 既有 14 个验证器测试（好 MIR、坏块、坏类型、重复 StorageLive、未 live 读/Drop 等）全过；回归见 §5。

## 4. 性能证据（readall 40k；单机 Windows debug 构建；`--check`）

| 场景 | 改动前（B3 起点 `a58ec9b1` 同机复测） | 改动后 | 变化 |
|---|---|---|---|
| readall 4k `--check`（4k 局部/4k 块） | 0.62s | **0.53–0.55s** | ≈1.15× |
| readall 40k `--check`（40k 局部 + 280k 临时槽 / 40,004 块） | **18.95s**（历史 14.9s） | **10.44–10.87s** | **≈1.8×** |
| H3 `many-blocks-4k`（4k 局部 + 4k 溢出检查块） | 1.17s（B2-R30） | **0.90s** | ≈1.3× |
| H3 `stress_h3_long` 总 | 8.24s（B2-R30） | **5.69s** | ≈1.45× |

- readall 40k 阶段（`MAN_PHASE_TIME=1`，改动后）：parse 0.15s、check 0.24s、lower 0.66s、**verify1 4.82s**（其中 liveness ≈3.34s + 验证循环 ≈1.5s）、borrow 0.09s、moves 0.40s、dce 0.33s、**verify2 4.28s**（verify 跑两遍：DCE 前后各一次）。
- 复现：生成器 = `fn main() i64 { let v0..v{N-1}: i64 = i; let mut sum = 0; sum = sum + v0; ...; return sum }`（N=4000/40000）；命令 `lanc --check readall.man`；阶段 `MAN_PHASE_TIME=1 lanc --check readall.man`。
- 剩余瓶颈（如实）：readall 40k 有 **280k 个溢出检查临时槽直到函数末才 StorageDead** → 活跃位集 5001 字/块；40k 块 × 5001 字：初始 `out` 与链上 `transfer` 各 clone ≈1.6GB，`bb1`（panic join，40k 前驱）子集扫描 40k×5001 字。下一步可选：**临时槽 StorageDead/生命周期收口**（lowering 让块内临时槽在语句/块末 dead → 位集缩到 ~625 字、out≈in 共享，预计数量级下降）；或 delta/稀疏位集；或 verify1/verify2 复用（DCE 未改动该函数时跳过重算）。本轮不声称 readall「已解决」——只做 worklist/共享位集/稀疏覆盖，14.9s→10.4–10.9s（≈1.8×）。

## 5. precheck、门、提交（回填）

- 测试数：1709 → **1712**；诊断码 **102**；内建名 **32 行**；文法 69/95/17。
- precheck 尝试 1 通过（2026-12-21 22:36:20–22:42:09，≈348.7s；开跑 HEAD `a58ec9b1`（B3 重置提交；修复 AI 窗口 423–462 已收尾、待命；D91 门中只读/待命）+B3-R1；`CARGO_INCREMENTAL=0`）：musl 0、crates 0、lanc 定向 0（70 行/**1071** passed/0 failed/1 ignored：l-mir/verify **17**（14→17）、borrow_soundness 44、replace_swap 2、const_strings 15、for_borrow 4、move_borrow 2、array_elem_flags 14、checks 383/1 ignored、box_field_move 6、init_flow 10、tuple_syntax 6、dap 107 等；未含 conformance 15）、clippy 0、fmt 0、evidence-counts 0；无重试/无失败。
- **官方门尝试 1 通过（稳定树；2026-12-21 22:42:09–22:54:21，≈731.7s；开跑 HEAD `a58ec9b1`（B3 重置提交；树含 B3-R1 未提交改动；D91 门中修复 AI 只读/待命 → 窗内无提交 `a58ec9b1..HEAD` 空）**：**exit 0 / 1712 passed / 0 failed / 6 ignored / 145 行 / 731.7s / `QUALITY GATE PASSED` / 门后孤儿 0**；fmt 0、clippy 0、Linux musl 过；QEMU boot smoke + H1 fuzz；`l-mir/verify` 17、`borrow_soundness` 44、`replace_swap` 2、`const_strings` 15、`for_borrow` 4、`move_borrow` 2、`array_elem_flags` 14、`array_init` 2、`checks` 383/1 ignored、`box_field_move` 6、`box_heap` 5、`init_flow` 10、`tuple_syntax` 6、`tuple_struct` 2、`real_bench` 5、`conformance` 15（完整）、`grammar_contract` 5、`nll` 2、`cli` 64、`dap` 107 等；`evidence counts` 门内 `EVIDENCE COUNTS OK`。**P-51**：窗内无提交（`a58ec9b1..HEAD` 空）→ 无需 P-51 重跑（门即稳定树）；**最终 1712 = 门 1712 + 0**（R30 1709 + `l-mir/verify` +3）。**D91 实测**：precheck 1 次 + 门 1 次；无测试失败/flake；门 731.7s（~12.2min）。
- **P-51**：窗内无提交（`a58ec9b1..HEAD` 空）→ 无需 P-51 重跑（门即稳定树）；见上。
- 最终：**1712 = 门 1712 + 0**；**提交**：**`a3c831db`**（`crates/l-mir/src/verify.rs` 活跃性 worklist/共享位集/稀疏覆盖表 + `crates/lanc/src/main.rs` `MAN_PHASE_TIME` + `crates/l-mir/tests/verify.rs` 14→17 + `evidence-counts.json`、B3-R1 证据、P-110、21 §343、22 GAP-25、17 编译器正确性行、三环 GL-09 GAP-25 行、B3 台账 + 状态提交）；**门后孤儿 0**；**下一轮 B3-R2 自动开始**。

## 6. 边界（如实）与后续

- **语义不变**：may-live（某路径 live 即算 live；只在部分路径 live 时另一条路径的读不报错——既有边界）；不可达块按全函数 StorageLive 过的局部打底；入口 ⊥。未改任何诊断码/文案/触发条件（既有验证器 14 测试 + 全量回归证明）。
- **性能边界**：readall 40k 10.4–10.9s 仍偏慢（见 §4 剩余瓶颈）；readall 为合成最坏例（40k 块/局部 + 280k 临时槽）；单机 Windows debug 构建；未做 release 构建/Linux 宿主测量；未改 lowering 的临时槽生命周期（**下一刀候选**：块内临时槽 StorageDead——同时利 H3/many-blocks/readall 与内存）；`MAN_PHASE_TIME` 仅为诊断开关（默认关）。
- **测试边界**：新增 3 个 liveness 语义测试（回边+join / kill 链 / 不可达 global）；readall 性能不进 `check.cmd`（H3 已含 many-blocks-4k 硬预算，`stress-h3.ps1` 手动跑）；未加 readall 到 H3（40k 太慢，10s 级；保留可复现生成器说明）。
- 仍缺（D90 全部 1.0 必做）：**GAP-25 余项**：夜间 `stress-h3-soak.ps1 -Hours 8` 实跑归档、Linux 宿主原生全量（无 WSL/无 Linux 宿主 → 未做）、多机/RSS 负载、parser 形式等价、`entry_alloca` 全槽类循环覆盖、**readall 40k 进一步优化（临时槽生命周期/稀疏位集）**、liveness worklist 进一步（本轮已做）；**GAP-03 余项**（FnMut/FnOnce、`*r` 引用 T/更广自别名、自定义迭代器、`&mut` match 绑定、OQ-U-07/08/09/线程锁 SMP）；**GAP-07 余项**（`validate`/EFAULT、页表/CR3、32 位 hosted/内核堆、`user_copy_*` 32 位 in-range、`cap_revoke_all(domain)`、TOCTOU/DMA）；GL-11c 余项（HashMap 其他键值/`Entry`/`for`/`try_with_capacity`、`Box<Vec<T>>` 多级方法、`Box<HashMap>`、std/async/TLS/threads、allocator/Region/PlatformSpec）；GAP-28 余项；GL-04f/GAP-19 余项；GL-11a/b/d/f–k、GL-08/09/10、手册/dogfood/契约、COMMON-01。
- **GAP-25 仍 🟡**（本轮 readall 40k 1.8× 改善；夜间 soak/Linux 宿主/多机/parser 等价/临时槽生命周期等仍在）；GAP-03/GL-11c/GAP-07/GL-04f 仍 🟡；Gate-L 未过、无发布；诊断码 **102**；测试 **1712**；文法 69/95/17；bins 128。
- **落点/经验**：① 活跃性优化的关键不只是「worklist」——**验证循环每块 clone 整份位集**与**入口块/join 的线性 find** 同样会 O(n²)（readall 4k 中间版本曾 32s：`Vec<(u32,bool)>` 的 `iter_mut().rev().find` 在 4k 个 StorageLive 的入口块上是 O(n²) → 改 HashMap 后 0.09s）；② **净效果 0 的块直接共享 `base`** + 链上后继直接共享前驱 `out`，让无 kill 的链 0 拷贝传播；③ 传播合并先做「子集/超集」扫描再决定是否 clone（`live⊆out` 换成共享，不 clone；`out⊆live` 跳过）；④ 无后继块不需要缓存/传播 `out`；⑤ readall 的真实根因在 lowering：**280k 个临时槽直到函数末才 StorageDead** → 活跃集虚高（位集 5001 字/块）；下一步应做临时槽生命周期收口（比继续调 verify 更根本）；⑥ 加 `MAN_PHASE_TIME` 让「哪一阶段慢」可量化（本轮 verify 两遍 ≈9s/18.95s 一眼可见），避免盲猜。
