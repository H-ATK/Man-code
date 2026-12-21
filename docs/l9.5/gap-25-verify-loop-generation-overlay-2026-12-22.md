# GAP-25 P0：验证循环去哈希/去分配（代数覆盖表 `over_gen/over_val/bl_gen` + `used_scratch` 复用 + `transfer_shared`/`live_apply` 小块线性化）——readall 40k `--check` 3.93–4.05s → **3.32–3.52s**（≈1.2×；B3 起点 18.95s → ≈5.6×）、verify1 2.42s → **1.73s**、readall 4k 0.42s → **0.36s**；`l-mir/tests/verify.rs` 20→22；测试 1724→1726；H3 仍过

> 台账：**B3** `docs/l9.5/mainline-40-rounds-2026-12-21-b3.md` R9；起点 HEAD `f28a5149`（B3-R8 收口）。
> 性质：**GAP-25（P0 编译器正确性/性能）**——B3-R6 后 readall 40k 3.93–4.05s（verify1 **2.42s** = liveness ≈0.9s + 验证循环 ≈1.5s；verify2 0.195s；lower 0.68–0.70s、moves 0.40s、dce 0.31s）。本轮压 **verify1**：验证循环每块 `over: HashMap` / `block_live: HashSet`（≈12 次 SipHash/块 × 40k 块）+ 每语句 `used_locals` 分配（≈8 万次）+ `Return` 的 `used_locals_operand` 分配（4 万次）；liveness 的 `transfer_shared` 每块建 `ops: HashMap` + `live_apply` 每调用建 `by_chunk: HashMap`。改成**代数覆盖表**（`gen` + 数组，O(1)、零分配、无 clear；越界局部回退老容器保持语义）+ **复用 scratch Vec** + 小块**线性 Vec** / 大块 HashMap 混合。**语义不变**（末次 StorageLive/Dead 生效、越界局部旧语义、同块重复 StorageLive 仍报）。**编译器轮 → D91 全量门 + 完整 conformance**。
> 诊断码仍 **102**（零新码）；内建名仍 **32 行**；**测试 1724 → 1726（+2：`l-mir/tests/verify.rs` 20→22）**；bins 仍 128；文法仍 69/95/17。

## 1. 背景（B3-R6 之后的 readall 40k 瓶颈）

- B3-R6：readall 40k 3.93–4.05s；阶段：parse 0.16、check 0.26、lower 0.70、**verify1 2.42**、borrow 0.08、moves 0.40、dce 0.31、verify2 0.195（R6 已把 DCE 后复验按改动函数摊掉）。readall 4k 0.42s；H3 many-blocks-4k 0.68s。
- verify1 的验证循环（`verify_fn`）：每块 `over.clear()`/`block_live.clear()` + 每块对每个 StorageLive/Dead 做 `HashSet::insert` / `HashMap::insert` / `HashMap::get`（readall 每块 ≈8 个 StorageLive/Dead + ≈4 个读 → ≈12 次 SipHash × 40k 块）；每语句 `used_locals(value)` 返回 `Vec`（≈8 万次小分配）；每块 `Return` 调 `used_locals_operand(op)` 再分配一次（4 万次）。
- liveness：`transfer_shared` 每块新建 `ops: HashMap<u32,bool>`（40k 次小分配 + 哈希）；`live_apply` 每次调用新建 `by_chunk: HashMap<usize, Vec<…>>`。

## 2. 实现（B3-R9；`crates/l-mir/src/verify.rs` 单文件；lowering/MIR 形状/诊断码/文案零改动）

1. **代数覆盖表**（验证循环）：`over_gen: Vec<u32>` + `over_val: Vec<bool>` + `bl_gen: Vec<u32>`（按 `nlocals` 分配一次，跨块复用）；每块 `gen = gen.wrapping_add(1)`（溢出则清表重来）：
   - `cur_live_gen(base, over_gen, over_val, gen, oor_over, local)`：`over_gen[i] == gen` → `over_val[i]`（本块末次写生效）；否则查 `base` 位集（`live_has`）；
   - `set_over_gen(...)`：`over_gen[i] = gen; over_val[i] = value`；
   - `mark_block_live(...)`：`bl_gen[i] == gen` → 重复 StorageLive（`E-MIR-DOUBLE-LIVE`）；否则置 `gen`；
   - 不再 `over.clear()`/`block_live.clear()`（代数表换 `gen` 即可）。
2. **越界局部回退**（畸形 MIR 语义保持）：`local >= nlocals` 时 `over`→ `oor_over: HashMap<u32,bool>`、块内 live → `oor_bl: HashSet<u32>`（每块 clear；正常 MIR 从不触发，分支预测友好）。保持旧行为：越界局部重复 `StorageLive` 仍报 `E-MIR-DOUBLE-LIVE`；越界 `StorageLive` 的覆盖仍生效（其后读该 id 不报 `E-MIR-NOT-LIVE`）；越界 id 不影响合法局部。
3. **`used_locals` 去分配**：拆 `fn collect_used_locals(rv, out: &mut Vec<LocalId>)`（无分配，追加）；`pub fn used_locals(rv)` 保留（包装）。验证循环复用 `used_scratch`（`clear` 后 `collect_used_locals`）；`block_uses_liveness` 也复用本地 scratch（不再每 Assign `used_locals` 分配）。
4. **`Return` 直接判**：`used_locals_operand` 至多一个局部 → `if let Operand::Copy(p) | Operand::Move(p) = op { cur_live_gen(... p.local.0 ...) }`（不再每块分配）。
5. **liveness 小块线性化**：`transfer_shared` 对 **≤128 条语句**的块用 `Vec<(u32,bool)>` 线性去重（末次写；readall 每块 ≈10 条 → 零哈希/零分配）；>128 条（入口/数万 StorageLive）仍用 HashMap 去重（避免 O(n²)）。`live_apply` 改为接收 **去重后的 `&[(u32,bool)]`**：≤256 个净操作用线性分组 `Vec<(chunk, list)>`（零哈希）；大块用 HashMap 分组。`changed` 判定与 chunk 分配/共享逻辑不变（只影响分组的容器）。
6. **未改**：MIR 形状、lowering、borrow、DCE、诊断码/文案/触发条件、内建名；`verify`/`verify_after_dce` 的对外行为与 R6 相同；`liveness` 的 worklist/分块位集/sink 逻辑不变（仅 transfer/live_apply 容器）。

## 3. 语义兼容性（为什么结论不变）

- 覆盖表：旧 `over` 是「本块内最后一次 StorageLive/Dead 生效」的 HashMap；代数表 `over_gen[i]==gen` 即本块写过、`over_val[i]` 为末次值——等价。`block_live` 旧是「本块已 StorageLive 过的集合」；`bl_gen[i]==gen` 等价。
- 越界局部：旧 HashMap/HashSet 对任意 `u32` 生效；新实现回退到 `oor_over`/`oor_bl`，逐条等价（含重复 StorageLive、覆盖生效、读越界 id 走 `live_has`=false 等）。
- `transfer_shared`/`live_apply`：净操作集合（local→末次值）与旧 HashMap 路径完全相同；`live_apply` 只按 chunk 分组应用（分组顺序不影响「每个 chunk 独立按 ops 置/清位」的结果），chunk 变化判定/共享（`next != *cur`、`changed`）逻辑不变。
- 测试：新增 2 个验证器测试钉住表示层语义（见 §4）；既有 20 个验证器测试（含 R1 回边/join/kill 链、R5 sink 跳过、R6 dce_track）全过。

## 4. 测试（`crates/l-mir/tests/verify.rs` 20→22；测试 1724→1726；bins 128）

- 新 **`validation_overlay_generation_last_write_wins`**：① 同块 `StorageLive _0 → StorageDead _0 → 读 _0` → `E-MIR-NOT-LIVE`（末次写 dead 覆盖空 base）；② 三块 `StorageLive(bb0) → StorageDead(bb1) → 再 StorageLive(bb2) → 读` → 通过（bb2 覆盖表 live 生效；同块两次 StorageLive 会 `E-MIR-DOUBLE-LIVE`，故用三块）；③ 多局部 `_0/_1` live、`_0` dead → 读 `_1` 通过、读 `_0` 报 `E-MIR-NOT-LIVE`。
- 新 **`validation_out_of_range_local_fallback_semantics`**：越界 `_7`（`nlocals=1`）重复 `StorageLive` 仍报 `E-MIR-DOUBLE-LIVE` 且合法 `_0` 已 live 不报 `NOT-LIVE`；越界 `StorageLive(_7)` 的覆盖仍生效（`Return _7` 不报 `NOT-LIVE`、`StorageDead _0` 合法）→ 与旧 HashMap/HashSet 语义一致。
- 既有 20 个验证器测试全过；回归：crates 6 个（l-mir 22）全过；`borrow_soundness` 44、`replace_swap` 4、`const_strings` 17、`for_borrow` 4、`move_borrow` 2、`array_elem_flags` 14、`array_init` 2、`checks` 383/1 ignored、`box_heap` 7、`box_field_move` 6、`init_flow` 10、`field_moves` 3、`nll` 2、`enum_drop` 3、`partial_init` 2、`tuple_syntax` 6、`tuple_struct` 2、`real_bench` 5、`closure_owned_capture` 6、`ref_container_borrow` 2、`hashmap` 5、`target32_*`、`cli` 64、`fmt` 7、`test_cmd` 26、`dap` 107 等（70 行/1085 passed/0 failed/1 ignored → 见 §5 回填）。
- `evidence-counts -Update`：bins 128、tests **1730**、ignored 6、cargo-passed **1724**、门预期 **1726** = manifest ✓。

## 5. 性能证据（readall 40k；单机 Windows debug；`--check`）

| 场景 | B3 起点 `a58ec9b1` | B3-R5 后 | B3-R6 后 | **B3-R9 后** | 相对 B3 起点 |
|---|---|---|---|---|---|
| readall 4k `--check` | 0.62s | 0.51–0.52s | 0.42s | **0.36s** | ≈1.7× |
| readall 40k `--check` | 18.95s | 5.50–5.57s | 3.93–4.05s | **3.32–3.52s** | **≈5.6×** |
| verify1（DCE 前，40k） | — | 2.38s | 2.42s | **1.73s** | — |
| verify2（DCE 后，40k） | — | 1.76s | 0.195s | 0.20s | — |

- readall 40k 阶段（`MAN_PHASE_TIME=1`，B3-R9）：parse 0.16s、check 0.25s、lower 0.68s、**verify1 1.73s**、borrow 0.08s、moves 0.41s、dce 0.31s（`dce-stats removed_assigns=0 removed_blocks=2 changed_fns=1`）、**verify2 0.20s**。
- readall 40k 实测三次：3.34s / 3.32s / 3.52s（`--check` exit 0）；readall 4k：0.36s / 0.36s。
- H3（B3-R9 后；`scripts\stress-h3.ps1 -Scale 1.0`）：10k-fn 1.91s/182.1MB；10k-fields 0.23s/4.7MB；100k-lines 2.07s/272.5MB（预算 10s/2048MB）；200-deep 0.23s exit1；**many-blocks-4k 0.46s**/50.5MB（R6 0.68s；R8 0.70s；B2-R30 1.17s）；H3 STRESS PASSED（硬预算）。
- 复现：生成器 = `fn main() i64 { let v0..v{N-1}: i64 = i; let mut sum = 0; sum = sum + v0; ...; return sum - 0i64 }`（N=4000/40000）；`lanc --check readall.man`；阶段 `MAN_PHASE_TIME=1 lanc --check readall.man`。
- 剩余瓶颈（如实）：verify1 1.73s 仍最大（按 R1 的 3.34/1.5 与 R5 的 2.38/1.76 差值估计：liveness ≈0.65s + 验证循环 ≈1.0s，**未再插桩**）；lower 0.68s、moves 0.41s、dce 0.31s。下一步候选：liveness 的 `preds`/`succs` `Vec<Vec>`（40k 小分配）→ 边表扁平化、`place_ty`/`rvalue_ty` 内联/去 Option、验证循环一次遍历同时算读集与 live、lowering 临时槽生命周期（R2 试过 `stmt_dead` 无收益）、readall 之外的夜间 soak/Linux 宿主/多机/parser 等价/`entry_alloca` 全槽类。**本轮不声称 readall「已解决」**——3.3–3.5s 仍偏慢（合成最坏例：320k 局部/40k 块）。

## 6. 测试 / 门 / 提交（回填）
- 测试数：1724 → **1726**；`l-mir/tests/verify.rs` 20→22；诊断码 **102**；内建名 **32 行**；文法 69/95/17；bins 128。
- H3（B3-R9 后）：（回填）
- precheck（D91 编译器轮：2 次尝试）——**尝试 1 失败**（2026-12-22 02:48:52–02:54:35，≈342.7s）：`clippy` 101（1 处 `-D warnings`：`clippy::collapsible_if`——`Return` 分支里 `if let Some(op) = value { if let Operand::Copy(p) | Move(p) = op { … } }` → 合并为 `if let Some(Operand::Copy(p) | Operand::Move(p)) = value { … }`）；其余 musl 0/crates 0/lanc 定向 0（70 行/1085/0/1）/fmt 0/evcounts 0；**已修**。**尝试 2 通过**（02:54:52–03:00:35，≈343.3s；开跑 HEAD `f28a5149`（B3-R8 收口）+B3-R9；`CARGO_INCREMENTAL=0`）：musl 0、crates 0、lanc 定向 0（70 行/**1085** passed/0 failed/1 ignored：l-mir/verify **22**、closure_owned_capture 6、box_heap 7、box_field_move 6、borrow_soundness 44、replace_swap 4、const_strings 17、for_borrow 4、move_borrow 2、array_elem_flags 14、checks 383/1 ignored、init_flow 10、tuple_syntax 6、dap 107 等；未含 conformance 15）、clippy 0、fmt 0、evidence-counts 0。
- **官方门尝试 1 通过（稳定树；2026-12-22 03:00:35–03:11:35，≈659.4s；开跑 HEAD `f28a5149`（B3-R8 收口；树含 B3-R9 未提交改动；D91 门中修复 AI 只读/待命 → 窗内无提交 `f28a5149..HEAD` 空）**：**exit 0 / 1726 passed / 0 failed / 6 ignored / 145 行 / 659.4s / `QUALITY GATE PASSED` / 门后孤儿 0**；fmt 0、clippy 0、Linux musl 过；QEMU boot smoke + H1 fuzz；`l-mir/verify` **22**、`closure_owned_capture` 6、`box_heap` 7、`box_field_move` 6、`borrow_soundness` 44、`replace_swap` 4、`const_strings` 17、`for_borrow` 4、`move_borrow` 2、`array_elem_flags` 14、`array_init` 2、`checks` 383/1 ignored、`init_flow` 10、`tuple_syntax` 6、`tuple_struct` 2、`real_bench` 5、`conformance` 15（完整）、`grammar_contract` 5、`nll` 2、`cli` 64、`dap` 107 等；`evidence counts` 门内 `EVIDENCE COUNTS OK`。**P-51**：窗内无提交（`f28a5149..HEAD` 空）→ 无需 P-51 重跑（门即稳定树）；**最终 1726 = 门 1726 + 0**（R8 1724 + `l-mir/verify` +2）。**D91 实测**：precheck 2 次（1 次 clippy 修复、1 次通过）+ 门 1 次；无测试失败/flake；门 659.4s（~11.0min）。
- **P-51**：窗内无提交（`f28a5149..HEAD` 空）→ 无需 P-51 重跑（门即稳定树）；见上。
- 最终：**1726 = 门 1726 + 0**；**提交**：**`785faf85`**（`crates/l-mir/src/verify.rs` + `crates/l-mir/tests/verify.rs` 20→22 + `evidence-counts.json`、B3-R9 证据、P-118、21 §351、22 GAP-25、17 编译器正确性行、三环 GL-09 GAP-25 行、B3 台账 + 状态提交）；**门后孤儿 0**；**下一轮 B3-R10 自动开始**。

## 7. 边界（如实）与后续
- **语义**：代数覆盖表/liveness 容器替换保持与旧 HashMap/HashSet 逐条等价（§3）；`E-MIR-DOUBLE-LIVE`（同块重复 StorageLive）判定不变；越界局部旧语义保留（`oor` 回退）；`live_apply` 只改分组容器；worklist/分块位集/sink 逻辑未动。测试 20 个既有 + 2 个新表示层语义测试 + 全量回归/conformance。
- **性能边界**：readall 40k 3.32–3.52s 仍偏慢；verify1 1.73s 最大（liveness ≈0.65 + 验证循环 ≈1.0，未插桩估计）；lower 0.68、moves 0.41、dce 0.31；readall 为合成最坏例；单机 Windows debug；未做 release/Linux 宿主/多机/夜间 `-Hours 8`/parser 形式等价/`entry_alloca` 全槽类；未改 lowering 临时槽；verify1 与 verify2 之间只做改动函数级复用（R6）；未做形式化。
- 仍缺（D90 全部 1.0 必做）：**GAP-25 余项**：夜间 `stress-h3-soak.ps1 -Hours 8` 实跑归档、Linux 宿主原生全量、多机/RSS 负载、parser 形式等价、`entry_alloca` 全槽类循环覆盖、readall 继续（liveness 边表/验证循环/临时槽生命周期）、H2 差分长期；**GAP-03 余项**：FnOnce、方法调用自动判写、`*r` 引用 T/更广自别名、自定义迭代器、`&mut` match/`if let` 绑定、OQ-U-07/08/09/线程锁 SMP；**GAP-07 余项**：映射/权限/页表校验（范围内未映射仍 UB）、`cap_revoke_all(domain)`（无任务/域模型）、`validate`/EFAULT 协议、故障处理、TOCTOU、页表隔离/CR3/独立地址空间、CoW/在途 DMA、MMIO 解映射、跨包域检查/链接分节、syscall 边界自动转换、checked 字节级/批量/多架构变体、`user_slice_addr`、32 位目标、重叠检测；GL-11c 余项（HashMap 其他键值/`Entry`/`for`、`Box<HashMap>` for/Entry、`try_with_capacity`、std/async/TLS/threads、allocator/Region/PlatformSpec）；GAP-28 余项（位域/寄存器布局 OQ-U-05、const 泛型 OQ-U-06、`const fn` 长度位置、枚举内指针、const 指针/函数指针聚合、两层以上别名）；GL-04f/GAP-19 余项；GL-11a/b/d/f–k、GL-08/09/10、手册/dogfood/契约、COMMON-01。
- **GAP-25 仍 🟡**（B3-R1/R5/R6/R9 四刀：readall 40k 18.95→3.32–3.52s ≈5.6×；夜间 soak/Linux 宿主/多机/parser 等价/临时槽生命周期/verify1 继续仍在）；GAP-03、GL-11c/GAP-30、GAP-07、GAP-28、GAP-19/GL-04f 仍 🟡；Gate-L 未过、无发布；诊断码 **102**；测试 **1726**；文法 69/95/17；bins 128。
- **落点/经验**：① 「每块 clear 的 HashMap/HashSet」在块数上万时是纯开销——**代数覆盖表**（`gen` 数组，每块 `gen+1`）是 O(1) 无分配替代，且不需要 `clear`（`over.clear()`/`block_live.clear()` 一并消失）；② 但语义不能丢：越界局部（畸形 MIR）在旧容器下是「任意 id 都可建条目」——按 `nlocals` 分配数组后要给越界 id 回退老容器（`oor_over`/`oor_bl`），测试钉住（重复 StorageLive、覆盖生效）；③ 逐语句 `used_locals() -> Vec` 在热循环里是隐含分配源——拆 `collect_used_locals(rv, &mut out)` + 复用 scratch（`used_locals` 保留包装）；`Return` 的 `used_locals_operand` 至多一个局部 → 直接匹配 `Operand::Copy|Move`；④ liveness 的 `transfer`/`live_apply`：小块（≤128 语句 / ≤256 净操作）用**线性 Vec** 就够（无哈希/无分配），大块（入口数万 StorageLive）仍走 HashMap 防 O(n²)——混合阈值比一刀切稳；⑤ 表示层语义测试很有价值：`validation_overlay_generation_last_write_wins` 的三块 case（同块两次 StorageLive 是 `E-MIR-DOUBLE-LIVE`，不能用来测「dead→relive」——第一版写错被测试抓住）；⑥ 收益核对：verify1 2.42→1.73（-0.69s ≈ -28%）、readall 40k 3.93–4.05→3.32–3.52（≈-15%）；`MAN_PHASE_TIME` 让每项改动可归因。

## 8. 备注
- 同轮只动 `crates/l-mir/src/verify.rs` + `crates/l-mir/tests/verify.rs`（verify 22）；lowering/borrow/DCE/codegen/诊断码/内建名零改动；readall 之外的 H3 待回填；未做 liveness 边表扁平化/验证循环单遍化（下一刀候选）。
