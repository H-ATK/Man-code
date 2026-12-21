# GAP-25 P0：DCE 后**局部复验**（`dce_track` 报改动函数 + `verify_after_dce` 只对改动函数重跑 `verify_fn`；跨函数/ISR/CS 检查仍全量；DCE 无操作时整段跳过）——readall 40k `--check` 5.50–5.57s → **3.93–3.98s**（≈1.4×；B3 起点 18.95s → ≈4.8×）、verify2 1.76s → **0.195s**、readall 4k 0.51–0.52 → **0.42s**；`l-mir/tests/verify.rs` 19→20；测试 1720→1721

> 台账：**B3** `docs/l9.5/mainline-40-rounds-2026-12-21-b3.md` R6；起点 HEAD `50bff11c`（B3-R5 收口）。
> 性质：**GAP-25（P0 编译器正确性/性能）**——B3-R5 后 readall 40k 仍 5.50–5.57s（verify1 2.38s + verify2 1.76s；readall 4k 0.51–0.52s）；**verify2 = DCE 之后的整模块复验**：readall 的 DCE 只清 `on_panic` 的 2 个不可达块（`dce-stats removed_assigns=0 removed_blocks=2 changed_fns=1`），main（40k 块）的 MIR 与 verify1 验证过的逐字节相同，却仍被 1.76s 地重验一遍。本轮：`dce_track` 返回**改动函数下标**；`verify_after_dce(mir, types, Some(&changed))` **跨函数事实/ISR/CS 检查全量重算**（DCE 可能删掉可达块里的调用/分配/CS 使用，改变调用图事实），但 `verify_fn` **只对改动函数重跑**；main 在 DCE 无操作时整段跳过 verify2。**语义不变**（未改动函数的 MIR 与 verify1 逐字节相同 → 类型/活跃性/验证结论不变；改动的函数与跨函数检查照旧全跑）。**编译器轮 → D91 全量门 + 完整 conformance**。
> 诊断码仍 **102**（零新码）；内建名仍 **32 行**；**测试 1720 → 1721（+1：`l-mir/tests/verify.rs` 19→20）**；bins 仍 128；文法仍 69/95/17。

## 1. 背景（B3-R5 收口后的 readall 40k 瓶颈）

- B3-R5：readall 40k 5.50–5.57s（verify1 2.38s ≈ liveness ≈0.9s + 验证循环 ≈1.5s；verify2 1.76s；readall 4k 0.51–0.52s；H3 many-blocks-4k 0.68s）。
- verify2 是「DCE 之后再验一遍」（14 章 §8.1 G-3：DCE 若破坏不变量要当场炸；`--check` 也必须走）。但 DCE 只改它实际清过块/删过赋值的函数：readall 的 `dce-stats` = `removed_assigns=0 removed_blocks=2 changed_fns=1`（只 `on_panic` 的 2 个不可达块被清），main 的 MIR 没变。整模块复验把 40k 块的 `verify_fn` 又跑了一遍（1.76s）。
- 本轮：① DCE 报告改动函数下标；② verify 拆成「逐函数检查」+「跨函数检查（事实/ISR/CS）」；DCE 后只重跑改动函数的逐函数检查；③ DCE 无改动时整段跳过 verify2（MIR 与 verify1 完全相同 → verify1 的全量结果即最终结果）。

## 2. 实现（B3-R6）

- **`crates/l-mir/src/dce.rs`**：新 `pub fn dce_track(mir: &mut Mir) -> (DceStats, Vec<usize>)`——`maybe changed` = `removed_assigns > 0 || removed_blocks > 0` 的函数在 `mir.fns` 中的下标（声明项跳过）；`dce(mir)` 改为 `dce_track(mir).0`（API 兼容）。
- **`crates/l-mir/src/verify.rs`**：`verify(mir, types)` → `verify_after_dce(mir, types, None)`（等价旧行为：逐函数全跑）；新 `pub fn verify_after_dce(mir, types, changed: Option<&[usize]>)`：
  - 跨函数事实（`alloc_usage`/`isr_static_usage`/`blocking`/`critical_section_usage`/`indirect_usage`/`unknown_external_usage`）、`critical_section_effects`、每个函数的 `check_isr_context` **始终全量执行**（DCE 可能清掉可达块里的调用/分配/CS 使用 → 调用图事实会变；ISR/CS 诊断依赖这些事实）；
  - `verify_fn(f, types, &mut diags)`：`changed = None` 时全跑；`Some(&[..])` 时只对该下标集合里的函数跑（其余函数「已用同一份 MIR 跑过 verify」由调用方保证）。
  - 逐函数检查 `verify_fn` 只依赖 `(f, types)`（不读跨函数事实）→ 未改动函数跳过是安全的。
- **`crates/l-mir/src/lib.rs`**：导出 `dce_track`、`verify_after_dce`。
- **`crates/lanc/src/main.rs`**：`let (dce_stats, changed_fns) = l_mir::dce_track(&mut lowered.mir);`（`MAN_PHASE_TIME=1` 时打印 `[phase] dce-stats removed_assigns=… removed_blocks=… changed_fns=…`）；`changed_fns.is_empty()` → 跳过 verify2（`MAN_PHASE_TIME` 时打印 `[phase] verify2 skipped (dce no-op)`）；否则 `verify_after_dce(&lowered.mir, &hir.types, Some(&changed_fns))`（`phase_mark!("verify2")` + `report_map` 照旧）。
- **未改**：MIR/lowering/borrow/move/DCE 规则/诊断码/文案/触发条件/内建名；verify1（`verify(...)`）行为完全不变；`no_alloc_violations` 等 DCE 后检查照旧（本就不在 verify2 里）。

## 3. 测试（`crates/l-mir/tests/verify.rs` 19→20；测试 1720→1721；bins 128）

- 新 **`dce_track_and_verify_after_dce_partial_recheck`**：构造两函数 MIR——f0 "bad"（没 `StorageLive` 就读 `_0` → `E-MIR-NOT-LIVE`）、f1 "clean"（正常返回 + 一个不可达块 → DCE 清它 → 进 changed）：
  - `verify(&mir, &types)` → 报 f0 的 `E-MIR-NOT-LIVE`（verify1 角色）；
  - `dce_track(&mut mir)` → `changed == vec![1usize]`（只 f1）；
  - `verify_after_dce(..., Some(&changed))` → **不再报** f0 的 `E-MIR-NOT-LIVE`（未改动函数不重验，调用方已在 verify1 报过）；
  - `verify_after_dce(..., None)` → 仍报 f0（等价全量 `verify`）。
- 既有 19 个验证器测试（含 R5 的 sink 跳过 2 例、R1 的 loop/join/kill/不可达）全过；回归：crates 6 个（l-mir 20）全过；`borrow_soundness` 44、`replace_swap` 4、`const_strings` 17、`for_borrow` 4、`move_borrow` 2、`array_elem_flags` 14、`array_init` 2、`checks` 383/1 ignored、`box_heap` 7、`box_field_move` 6、`init_flow` 10、`field_moves` 3、`nll` 2、`enum_drop` 3、`partial_init` 2、`tuple_syntax` 6、`tuple_struct` 2、`real_bench` 5、`closure_owned_capture` 3、`ref_container_borrow` 2、`hashmap` 5、`target32_*`、`cli` 64、`fmt` 7、`test_cmd` 26、`dap` 107 等（70 行/1080 passed/0 failed/1 ignored → 见 §5 回填）。
- `evidence-counts -Update`：bins 128、tests **1725**、ignored 6、cargo-passed **1719**、门预期 **1721** = manifest ✓。

## 4. 性能证据（readall 40k；单机 Windows debug；`--check`）

| 场景 | B3 起点 `a58ec9b1` | B3-R1 后 | B3-R5 后 | **B3-R6 后** | 相对 B3 起点 |
|---|---|---|---|---|---|
| readall 4k `--check` | 0.62s | 0.53–0.55s | 0.51–0.52s | **0.42s** | ≈1.5× |
| readall 40k `--check` | 18.95s | 10.44–10.87s | 5.50–5.57s | **3.93–3.98s** | **≈4.8×** |
| verify1（DCE 前，40k） | — | 4.82s | 2.38s | 2.42s（未变） | — |
| verify2（DCE 后，40k） | — | 4.28s | 1.76s | **0.195s**（只算事实 + on_panic） | — |

- readall 40k 阶段（`MAN_PHASE_TIME=1`，B3-R6）：parse 0.16s、check 0.26s、lower 0.70s、**verify1 2.42s**、borrow 0.08s、moves 0.40s、dce 0.31s（`dce-stats removed_assigns=0 removed_blocks=2 changed_fns=1`）、**verify2 0.195s**（cross-fn 事实 ≈0.1s + on_panic ≈0.1s）。
- H3（B3-R6 后；`scripts\stress-h3.ps1 -Scale 1.0`）：10k-fn 2.09s/182.0MB；10k-fields 0.22s/4.7MB；100k-lines 2.46s/253.4MB（预算 10s/2048MB）；200-deep 0.23s exit1；many-blocks-4k 0.68s/52.6MB（R4 0.92s；B2-R30 1.17s）；H3 STRESS PASSED（硬预算）。
- 复现：生成器 = `fn main() i64 { let v0..v{N-1}: i64 = i; let mut sum = 0; sum = sum + v0; ...; return sum - 0i64 }`（N=4000/40000）；`lanc --check readall.man`；阶段 `MAN_PHASE_TIME=1 lanc --check readall.man`。
- 剩余瓶颈（如实）：verify1 2.42s = liveness ≈0.9s + 验证循环 ≈1.5s（按 R1 的 3.34/1.5 与差值估计，未再插桩），仍是最大项；lower 0.70s、moves 0.40s、dce 0.31s。下一步候选：验证循环复用/减少 `used_locals` 分配、临时槽生命周期（R2 试过 `stmt_dead` 无收益；R5 sink 跳过+分块后可再评估）、readall 之外的夜间 soak/Linux 宿主/多机/parser 等价/`entry_alloca` 全槽类。**本轮不声称 readall「已解决」**——3.9–4.0s 仍偏慢（合成最坏例：320k 局部/40k 块）。

## 5. 测试 / 门 / 提交（回填）
- 测试数：1720 → **1721**；`l-mir/tests/verify.rs` 19→20；诊断码 **102**；内建名 **32 行**；文法 69/95/17；bins 128。
- H3（B3-R6 后；`scripts\stress-h3.ps1 -Scale 1.0`）：10k-fn 2.09s/182.0MB；10k-fields 0.22s/4.7MB；100k-lines 2.46s/253.4MB（预算 10s/2048MB）；200-deep 0.23s exit1；many-blocks-4k 0.68s/52.6MB（R4 0.92s；B2-R30 1.17s）；H3 STRESS PASSED（硬预算）。
- precheck（D91 编译器轮：2 次尝试）——**尝试 1 失败**（2026-12-22 01:16:58–01:22:42，≈344.6s）：`clippy` 101（1 处 `-D warnings`：`clippy::unnecessary_map_or` `verify.rs` 的 `changed.map_or(true, |c| c.contains(&i))` → 改 `changed.is_none_or(|c| c.contains(&i))`）；其余 musl 0/crates 0/lanc 定向 0（70 行/1080/0/1）/fmt 0/evcounts 0；**已修**。**尝试 2 通过**（01:22:58–01:28:39，≈341.2s；开跑 HEAD `50bff11c`（B3-R5 收口）+B3-R6；`CARGO_INCREMENTAL=0`）：musl 0、crates 0、lanc 定向 0（70 行/**1080** passed/0 failed/1 ignored：l-mir/verify **20**、box_heap 7、box_field_move 6、borrow_soundness 44、replace_swap 4、const_strings 17、for_borrow 4、move_borrow 2、array_elem_flags 14、checks 383/1 ignored、init_flow 10、tuple_syntax 6、dap 107 等；未含 conformance 15）、clippy 0、fmt 0、evidence-counts 0。
- **官方门尝试 1 通过（稳定树；2026-12-22 01:28:39–01:39:13，≈634.4s；开跑 HEAD `50bff11c`（B3-R5 收口；树含 B3-R6 未提交改动；D91 门中修复 AI 只读/待命 → 窗内无提交 `50bff11c..HEAD` 空）**：**exit 0 / 1721 passed / 0 failed / 6 ignored / 145 行 / 634.4s / `QUALITY GATE PASSED` / 门后孤儿 0**；fmt 0、clippy 0、Linux musl 过；QEMU boot smoke + H1 fuzz；`l-mir/verify` **20**、`box_heap` 7、`box_field_move` 6、`borrow_soundness` 44、`replace_swap` 4、`const_strings` 17、`for_borrow` 4、`move_borrow` 2、`array_elem_flags` 14、`array_init` 2、`checks` 383/1 ignored、`init_flow` 10、`tuple_syntax` 6、`tuple_struct` 2、`real_bench` 5、`conformance` 15（完整）、`grammar_contract` 5、`nll` 2、`cli` 64、`dap` 107 等；`evidence counts` 门内 `EVIDENCE COUNTS OK`。**P-51**：窗内无提交（`50bff11c..HEAD` 空）→ 无需 P-51 重跑（门即稳定树）；**最终 1721 = 门 1721 + 0**（R5 1720 + `l-mir/verify` +1）。**D91 实测**：precheck 2 次（1 次 clippy 修复、1 次通过）+ 门 1 次；无测试失败/flake；门 634.4s（~10.6min）。
- **P-51**：窗内无提交（`50bff11c..HEAD` 空）→ 无需 P-51 重跑（门即稳定树）；见上。
- 最终：**1721 = 门 1721 + 0**；**提交**：**`1a131377`**（`crates/l-mir/src/{dce,verify,lib}.rs` + `crates/lanc/src/main.rs` + `crates/l-mir/tests/verify.rs` 19→20 + `evidence-counts.json`、B3-R6 证据、P-115、21 §348、22 GAP-25、17 编译器正确性行、三环 GL-09 GAP-25 行、B3 台账 + 状态提交）；**门后孤儿 0**；**下一轮 B3-R7 自动开始**。

## 6. 边界（如实）与后续
- **语义等价性**：未改动函数的 `verify_fn` 不重跑——因为其 MIR 与 verify1 验证的逐字节相同，且 `verify_fn` 只依赖 `(f, types)`；**跨函数事实/CS/ISR 检查始终全量**（覆盖 DCE 清掉可达块调用/分配导致的事实变化）；DCE 无操作时整段跳过（MIR 相同 → verify1 全量结果即最终结果）。改动函数的逐函数检查 + 全量跨函数检查 = 原 verify2 的全部检查。
- **性能边界**：readall 3.9–4.0s 仍偏慢（verify1 2.42s 最大；lower/moves/dce 共 1.4s）；readall 为合成最坏例；DCE 若改动 main（常见于含死赋值的程序）则 verify2 仍需重验 main；单机 Windows debug；未做 release/Linux 宿主/多机；未改 lowering 临时槽；verify1 与 verify2 之间只做「改动函数」级复用（未做函数内增量）；未做夜间 soak/`-Hours 8`/parser 形式等价/`entry_alloca` 全槽类。
- 仍缺（D90 全部 1.0 必做）：**GAP-25 余项**：夜间 `stress-h3-soak.ps1 -Hours 8` 实跑归档、Linux 宿主原生全量、多机/RSS、parser 形式等价、`entry_alloca` 全槽类循环覆盖、readall 继续（verify1 验证循环/临时槽生命周期）、H2 差分长期；**GAP-03 余项**：FnMut/FnOnce、更广自别名、自定义迭代器、`&mut` match/`if let` 绑定、OQ-U-07/08/09/线程锁 SMP；**GAP-07 余项**：`validate`/EFAULT、页表/CR3、32 位 hosted/内核堆、`user_copy_*` 32 位 in-range、`cap_revoke_all(domain)`、TOCTOU/DMA；GL-11c 余项（HashMap 其他键值/`Entry`/`for`、`Box<HashMap>` for/Entry、`try_with_capacity`、std/async/TLS/threads、allocator/Region/PlatformSpec）；GAP-28 余项；GL-04f/GAP-19 余项；GL-11a/b/d/f–k、GL-08/09/10、手册/dogfood/契约、COMMON-01。
- **GAP-25 仍 🟡**（本轮 readall 40k 5.5→3.9–4.0s；夜间 soak/Linux 宿主/多机/parser 等价/临时槽生命周期/verify1 验证循环等仍在）；GAP-03、GL-11c/GAP-30、GAP-07、GAP-28、GAP-19/GL-04f 仍 🟡；Gate-L 未过、无发布；诊断码 **102**；测试 **1721**；文法 69/95/17；bins 128。
- **落点/经验**：① 「DCE 后复验」的代价可以按**改动函数**摊：DCE 本就按函数独立、天然知道改过谁（`dce_track` 返回下标）；② 复验要分两层：**逐函数检查**（`verify_fn`，纯 `(f, types)`）可跳过未改动函数；**跨函数检查**（调用图事实/ISR/CS）必须全量重算——DCE 清不可达块可能改掉调用/分配/静态使用的事实；③ 跳过条件要写清契约（「未列出函数已用同一份 MIR 跑过 verify」）并配测试（`None` 等价全量；`Some(&changed)` 不重报未改动函数；`dce_track` 下标准确）；④ DCE 无改动时整段跳过是「MIR 相同 → verify1 全量结果即最终结果」的直接推论（R2 曾试过同思路但当时只在「DCE 完全无操作」时触发、而 readall 的 DCE 会清 2 块 → 不触发；本轮把「局部改动」也覆盖了）；⑤ `MAN_PHASE_TIME` 的 `dce-stats`（含 `changed_fns`）让「为什么 verify2 变快」可核对。

## 7. 备注
- 同轮未改 lowering/临时槽；verify1 仍全量（readall 40k 2.42s）；后续若要再压 readall：验证循环（`used_locals`/`place_ty`/`rvalue_ty`）或让 DCE 不动 `on_panic` 的不可达块（不在本轮范围）。
