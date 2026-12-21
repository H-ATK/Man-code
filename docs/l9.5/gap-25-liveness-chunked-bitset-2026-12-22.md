# GAP-25 P0：MIR 验证器活跃性改**分块持久位集**（`Rc<Vec<Rc<[u64;64]>>>`，只分配被改动的 chunk）+ 跳过「无读/无 dead/无 drop 的 `unreachable` 汇合块」（panic/trap）——readall 40k `--check` 10.44–10.87s → **5.50–5.57s**（≈1.95×；B3 起点 18.95s → ≈3.4×）、readall 4k 0.53s、H3 many-blocks-4k 0.90–0.92→**0.68s**（≈1.35×）；`l-mir/tests/verify.rs` 17→19；测试 1718→1720

> 台账：**B3** `docs/l9.5/mainline-40-rounds-2026-12-21-b3.md` R5；起点 HEAD `13b7b530`（B3-R4 收口）。
> 性质：**GAP-25（P0 编译器正确性/性能）**——B3-R1 后 readall 40k 仍 10.44–10.87s（verify1 4.82s + verify2 4.28s；readall 4k 0.53s）；根因两条：① 位集仍按**整份 5001 字/块**（320,010 局部 / 64）共享——链式 CFG 上每块 kill 7 个临时槽 + live 7 个新临时槽，`transfer`/传播要把整份 `out` clone 一遍（40k 块 × 40KB × 2 方向 ≈ 3GB 拷贝）；② panic/trap 汇合块有 4 万个前驱，活跃性把每个前驱的 7 个临时槽并进它 → `live_in` 越并越大（5001 字），每个前驱都触发一次整份并集（≈2s）。本轮：**分块持久位集**（每 chunk 4096 位；只分配被改动的 chunk，其余共享 `Rc`）+ **sink 跳过**（`unreachable` 终结符且块内无读/无 `StorageDead`/无 `Drop` 的块不参与活跃性传播；其语句仍逐条验证）。**语义不变**（may-live 并集、入口 ⊥、不可达块 `global` 打底）；无 lowering/MIR 形状/诊断码/行为变化。**codegen/编译器轮 → D91 全量门 + 完整 conformance**。
> 诊断码仍 **102**（零新码）；内建名仍 **32 行**；**测试 1718 → 1720（+2：`l-mir/tests/verify.rs` 17→19）**；bins 仍 128；文法仍 69/95/17。

## 1. 背景（B3-R1 收口后的 readall 40k 瓶颈）

- B3-R1：readall 40k 18.95 → 10.44–10.87s（verify1 4.82s、verify2 4.28s；liveness ≈3.34s + 验证循环 ≈1.5s；readall 4k 0.53–0.55s、H3 many-blocks-4k 0.90s）。R1 的 `liveness`：worklist + `Rc<Vec<u64>>` 共享 + 净零共享 + 子集/超集换共享 + 无后继块不缓存；验证循环 `base` 只读 + 稀疏覆盖表 `over`。
- 剩余（R1 §4 如实记录）：readall 40k = 320,010 局部（40k `v_i` + 280k 溢出检查临时槽，直到函数末才 StorageDead）→ 位集 **5001 字/块**；40,004 块。
  - 链式 CFG：每块 kill 7 个旧临时槽 + live 7 个新临时槽 → `live_in`/`out` 内容不同 → 整份 5001 字位集 clone（40KB × 40k 块 × 2 方向 ≈ 3GB）。
  - panic/trap 汇合块（`call @l.panic; unreachable`）有 4 万个前驱 → 并集把全部 280k 临时槽并进 `live_in`（越并越大 → 5001 字），每个前驱都触发整份合并/比较（≈2s）。
- 本轮两条一起做：**分块持久位集**（修 ①）+ **sink 跳过**（修 ②）。

## 2. 实现（B3-R5，`crates/l-mir/src/verify.rs`）

- **分块持久位集**：`type LiveSet = Rc<Vec<Rc<[u64; 64]>>>`（`LiveChunk = [u64; 64]`；每 chunk 4096 位、79 个 chunk 覆盖 readall 40k 的 320,010 局部）。
  - `live_apply(base, ops)`：净操作按 chunk 分组；只 clone 被改动的 chunk（`next != cur` 才 `Rc::new`），其余 chunk 指针直接复用；净变化 0 → 共享 `base`。
  - `live_union(a, b)`：`Rc::ptr_eq` 相同的 chunk 跳过；`x ⊇ y` 复用 `x`、`y ⊇ x` 复用 `y`；只有真交叉才分配新 chunk。
  - `live_compare(a, b)`：返回 `(a_has_extra, b_has_extra)`（a 有而 b 没有 / b 有而 a 没有）；Rc 相同的 chunk 跳过 → 子集/超集判定只扫差异 chunk。
  - `live_is_empty(set)`：**从末尾 chunk 往前**扫（readall 的临时槽在高位 → 快速判非空）；`live_has`：chunk/word/bit 定位。
  - `liveness`：`preds`/`succs`（sink 不是传播目标）；`global` 由全函数 `StorageLive` 掩码按 chunk 构造；`live_in`/`out` 为 `Vec<LiveSet>`；worklist 传播：`Rc::ptr_eq` → 跳过；`empty` 共享 `out`；否则 `live_compare` 判子集/超集（`out ⊆ live_in` 无变化 / `live_in ⊆ out` 换共享 / 交叉 `live_union`）；`out[si]` 重算后指针变化即入队（与 B3-R1 相比不再深比较整份位集——`transfer` 未变时共享 base，内容相等的不同 Rc 最多多传播一轮、随后被 `live_compare` 判为无变化而收敛）。
  - 验证循环：`base: &LiveSet`（只读共享）；`over`/`block_live` **跨块复用**（每块 `clear()`；readall 40k 块少 8 万次 HashMap/HashSet 分配）；`cur_live(&LiveSet, &over, local)` / `set_over` 签名随改。
- **sink 跳过**：`block_uses_liveness(block)`——块内有 `StorageDead` / `Drop` / `Assign` 的右值读局部（与验证循环同一判据 `used_locals(value)`）则依赖 `live_in`；`sink[bi] = matches!(terminator, Unreachable) && !block_uses_liveness(b)`。
  - sink **不作为传播目标**（`succs` 过滤掉 sink）→ panic/trap 块不再把 4 万前驱的临时槽并进来；`live_in[sink]` 保持 `empty`/`global`（不被读）。
  - sink 块**仍逐条验证**：`StorageLive` 重复（`block_live`）、类型、`Assign` 类型/写目标、`Panic`/`Asm`、终结符；因 `block_uses_liveness` 保证无读/无 `StorageDead`/无 `Drop`，验证循环不会对 sink 调 `cur_live`（逐条对应关系见注释与测试）。
  - 含读 / 含 `StorageDead` / 含 `Drop` 的 `unreachable` 块**不是** sink——仍按 `live_in` 校验（不可达块 `global` 打底）。
- **未改**：MIR 形状、lowering、borrow/move/DCE、codegen、诊断码/文案/触发条件、内建名；`liveness` 对外语义（may-live 并集、入口 ⊥、不可达 `global`）与 R1/旧实现一致。

## 3. 测试（`crates/l-mir/tests/verify.rs` 17→19；测试 1718→1720；bins 128）

- 新 **`liveness_read_free_unreachable_sink_is_skipped_but_still_checked`**：
  - 正例：bb0 `StorageLive _0/_1` → `SwitchInt(_0)` → bb1（sink：`StorageLive _2; _2 = 1i64; Unreachable`）/ bb2（`Return _1`）→ 验证通过（sink 无读，不误报、不影响 bb2 的 `_1` 活跃）；
  - 负例：sink 块里重复 `StorageLive _2` → 仍报 `E-MIR-DOUBLE-LIVE`（sink 的语句照常验证）。
- 新 **`liveness_unreachable_block_with_reads_or_dead_is_still_checked`**：
  - 负例 A：`unreachable` 块里 `_0 = _2`（读从未 live 的 `_2`）→ 不是 sink → `E-MIR-NOT-LIVE`；
  - 负例 B：`unreachable` 块里 `StorageDead _2`（从未 live）→ 不是 sink → `E-MIR-DEAD-NOT-LIVE`。
- 既有 17 个验证器测试（含 B3-R1 的 loop back-edge/join、StorageDead 链、不可达 global、好/坏 MIR 覆盖）全过；回归：crates 6 个（l-mir 19）全过；`borrow_soundness` 44、`replace_swap` 4、`const_strings` 17、`for_borrow` 4、`move_borrow` 2、`array_elem_flags` 14、`array_init` 2、`checks` 383/1 ignored、`box_heap` 7、`box_field_move` 6、`init_flow` 10、`field_moves` 3、`nll` 2、`enum_drop` 3、`partial_init` 2、`tuple_syntax` 6、`tuple_struct` 2、`real_bench` 5、`closure_owned_capture` 3、`ref_container_borrow` 2、`hashmap` 5、`target32_*`、`cli` 64、`fmt` 7、`test_cmd` 26、`dap` 107 等（70 行/1079 passed/0 failed/1 ignored → 见 §4）。
- `evidence-counts -Update`：bins 128、tests **1724**、ignored 6、cargo-passed **1718**、门预期 **1720** = manifest ✓。

## 4. 性能证据（readall 40k；单机 Windows debug；`--check`）

| 场景 | B3 起点 `a58ec9b1` | B3-R1 后 | **B3-R5 后** | 相对 B3 起点 |
|---|---|---|---|---|
| readall 4k `--check` | 0.62s | 0.53–0.55s | **0.53s**（冷启动首跑 1.72s 为磁盘/AV 噪声） | ≈1.17× |
| readall 40k `--check` | 18.95s | 10.44–10.87s | **5.50–5.57s** | **≈3.4×** |
| verify1（DCE 前验证，40k） | ~9s 级（B2-R7 后） | 4.82s | **2.38s** | — |
| verify2（DCE 后验证，40k） | — | 4.28s | **1.76s** | — |
| H3 many-blocks-4k | 1.17s（B2-R30） | 0.90s | **0.68s**（/52.6MB） | ≈1.7× |

- readall 40k 阶段（`MAN_PHASE_TIME=1`，B3-R5）：parse 0.15s、check 0.24s、lower 0.67s、**verify1 2.38s**、borrow 0.09s、moves 0.40s、dce 0.30s、**verify2 1.76s**（verify 两遍：DCE 前后各一次；DCE 对 readall 只清 `on_panic` 的 2 个不可达块 → 仍重验）。
- 复现：生成器 = `fn main() i64 { let v0..v{N-1}: i64 = i; let mut sum = 0; sum = sum + v0; ...; return sum - 0i64 }`（N=4000/40000）；`lanc --check readall.man`；阶段 `MAN_PHASE_TIME=1 lanc --check readall.man`。
- 剩余瓶颈（如实）：verify1 2.38s ≈ liveness ≈0.9s + 验证循环 ≈1.5s（按 R1 的 liveness≈3.34s/验证≈1.5s 与差值估计；未再单独插桩）；验证循环的 1.5s 主要是逐语句 `place_ty`/`rvalue_ty`/`used_locals`（40k 块 × 3 语句 × 2 遍）。下一步候选：验证循环复用/减少 `used_locals` 分配、verify2 局部重验（DCE 只改 `on_panic` 时仅重验该函数——需拆 `verify` 跨函数检查，B3-R2 试过 DCE no-op 跳过未触发，待更细设计）、临时槽生命周期。**本轮不声称 readall「已解决」**——5.5s 仍偏慢（合成最坏例：320k 局部/40k 块）。

## 5. 测试 / 门 / 提交（回填）
- 测试数：1718 → **1720**；`l-mir/tests/verify.rs` 17→19；诊断码 **102**；内建名 **32 行**；文法 69/95/17；bins 128。
- H3（B3-R5 后；`scripts\stress-h3.ps1 -Scale 1.0`）：10k-fn 2.38s/177.4MB；10k-fields 0.23s/4.7MB；100k-lines 2.29s/253.4MB（预算 10s/2048MB）；200-deep 0.23s exit1；**many-blocks-4k 0.68s/52.6MB**（R4 0.92s；B2-R30 1.17s）；H3 STRESS PASSED（硬预算）。
- precheck（D91 编译器轮：共 3 次尝试）——**尝试 1 失败**（2026-12-22 00:39:04–00:45:00，≈356.6s）：`clippy` 101（2 处 `-D warnings`：`clippy::rc_clone_in_vec_init` `live_empty` 的 `vec![Rc::new([0;64]); nc]` → 改先建 `zero` 再 `vec![Rc::clone(&zero); nc]`；`clippy::collapsible_if` `block_uses_liveness` 的 `Assign` 分支 → 改成 `Assign { value, .. } if !used_locals(value).is_empty()` 守卫）；其余 musl 0/crates 0/lanc 定向 0/fmt 0/evcounts 0；**已修**。**尝试 2 失败**（00:45:24–00:49:56，≈272.0s）：musl 0/crates 0/clippy 0/fmt 0/evcounts 0；`lanc` 101：仅 `dap_exception_step_in_then_continue_ends_process`（`dap.rs:175` `recv_timeout(20s)` 超时）——= **待修 §3.2 已知 DAP 测试超时 flake（修复 AI 范围；R26/R27/R29 各 1 次 → B3-R5 第 4 次）**，与 B3-R5 改动无关（本改动只动 `l-mir/src/verify.rs` 活跃性内部实现）。**尝试 3 通过**（00:50:06–00:55:10，≈303.9s；开跑 HEAD `13b7b530`（B3-R4 收口）+B3-R5；`CARGO_INCREMENTAL=0`）：musl 0、crates 0、lanc 定向 0（70 行/**1079** passed/0 failed/1 ignored：l-mir/verify **19**、box_heap 7、box_field_move 6、borrow_soundness 44、replace_swap 4、const_strings 17、for_borrow 4、move_borrow 2、array_elem_flags 14、checks 383/1 ignored、init_flow 10、tuple_syntax 6、dap 107 等；未含 conformance 15）、clippy 0、fmt 0、evidence-counts 0。
- **官方门尝试 1 通过（稳定树；2026-12-22 00:55:10–01:06:16，≈665.9s；开跑 HEAD `13b7b530`（B3-R4 收口；树含 B3-R5 未提交改动；D91 门中修复 AI 只读/待命 → 窗内无提交 `13b7b530..HEAD` 空）**：**exit 0 / 1720 passed / 0 failed / 6 ignored / 145 行 / 665.9s / `QUALITY GATE PASSED` / 门后孤儿 0**；fmt 0、clippy 0、Linux musl 过；QEMU boot smoke + H1 fuzz；`l-mir/verify` **19**、`box_heap` 7、`box_field_move` 6、`borrow_soundness` 44、`replace_swap` 4、`const_strings` 17、`for_borrow` 4、`move_borrow` 2、`array_elem_flags` 14、`array_init` 2、`checks` 383/1 ignored、`init_flow` 10、`tuple_syntax` 6、`tuple_struct` 2、`real_bench` 5、`conformance` 15（完整）、`grammar_contract` 5、`nll` 2、`cli` 64、`dap` 107 等；`evidence counts` 门内 `EVIDENCE COUNTS OK`。**P-51**：窗内无提交（`13b7b530..HEAD` 空）→ 无需 P-51 重跑（门即稳定树）；**最终 1720 = 门 1720 + 0**（R4 1718 + `l-mir/verify` +2）。**D91 实测**：precheck 3 次（1 次 clippy 修复、1 次已知 DAP flake 重试、1 次通过）+ 门 1 次；门 665.9s（~11.1min）。
- **P-51**：窗内无提交（`13b7b530..HEAD` 空）→ 无需 P-51 重跑（门即稳定树）；见上。
- 最终：**1720 = 门 1720 + 0**；**提交**：**`2ca91402`**（`crates/l-mir/src/verify.rs` 分块持久位集 + sink 跳过 + `over`/`block_live` 复用 + `crates/l-mir/tests/verify.rs` 17→19 + `evidence-counts.json`、B3-R5 证据、P-114、21 §347、22 GAP-25、17 编译器正确性行、三环 GL-09 GAP-25 行、B3 台账 + 状态提交）；**门后孤儿 0**；**下一轮 B3-R6 自动开始**。

## 6. 边界（如实）与后续
- **语义不变**：may-live 并集、入口 ⊥、不可达 `global` 打底；`StorageDead`/`Drop`/读仍按 `live_in` 校验；sink 只跳过「`unreachable` 且无读/无 `StorageDead`/无 `Drop`」的块（其语句仍逐条验证：重复 `StorageLive`、类型、写目标等）；含读/Dead/Drop 的 `unreachable` 块仍校验（回归测试覆盖）。
- **性能边界**：readall 5.50–5.57s 仍偏慢（验证循环 ≈1.5s×2、lower 0.67s、moves 0.40s、dce 0.30s）；readall 为合成最坏例（320k 局部/40k 块/280k 临时槽）；单机 Windows debug 构建；未做 release/Linux 宿主/多机；未改 lowering 临时槽生命周期（下一刀候选）；verify1/verify2 不复用（DCE 改 `on_panic` 即整模块重验）；未做夜间 soak/`-Hours 8`/parser 形式等价/`entry_alloca` 全槽类。
- 仍缺（D90 全部 1.0 必做）：**GAP-25 余项**：夜间 `stress-h3-soak.ps1 -Hours 8` 实跑归档、Linux 宿主原生全量、多机/RSS、parser 形式等价、`entry_alloca` 全槽类循环覆盖、readall 继续（验证循环/临时槽生命周期/verify2 局部重验）、H2 差分长期；**GAP-03 余项**：FnMut/FnOnce、更广自别名、自定义迭代器、`&mut` match/`if let` 绑定、OQ-U-07/08/09/线程锁 SMP；**GAP-07 余项**：`validate`/EFAULT、页表/CR3、32 位 hosted/内核堆、`user_copy_*` 32 位 in-range、`cap_revoke_all(domain)`、TOCTOU/DMA；GL-11c 余项（HashMap 其他键值/`Entry`/`for`、`Box<HashMap>` for/Entry、`try_with_capacity`、std/async/TLS/threads、allocator/Region/PlatformSpec）；GAP-28 余项；GL-04f/GAP-19 余项；GL-11a/b/d/f–k、GL-08/09/10、手册/dogfood/契约、COMMON-01。
- **GAP-25 仍 🟡**（本轮 readall 40k 10.44–10.87s→5.50–5.57s；夜间 soak/Linux 宿主/多机/parser 等价/临时槽生命周期/验证循环等仍在）；GAP-03、GL-11c/GAP-30、GAP-07、GAP-28、GAP-19/GL-04f 仍 🟡；Gate-L 未过、无发布；诊断码 **102**；测试 **1720**；文法 69/95/17；bins 128。
- **落点/经验**：① 位集共享粒度要匹配「每次变化的大小」：readall 每块只动末尾 1–2 个 chunk，却整份 5001 字 clone → 切 chunk（4096 位）后只 clone 变动的 chunk，其余 `Rc` 共享；② **汇合块（panic/trap）是并集放大点**：4 万前驱各带 7 个互不相同的临时槽 → `live_in` 越并越大、每个前驱整份合并；而这类块「无读/无 dead/无 drop」→ 跳过活跃性传播（其语句仍验证），直接消掉 40k 次合并；③ 一并跳过「无后继块」的 out 缓存（R1 已有）+ sink 过滤 `succs`；④ 空集判断从**末尾 chunk** 扫（临时槽在高位）→ 快速返回；⑤ 指针变化即入队、不再深比较整份位集（R1 的 `*new_out != *out[si]` 深比较在分块后会很贵）；⑥ `over`/`block_live` 跨块复用（clear）省 8 万次分配；⑦ 负例要钉住「sink 的语句仍验证」与「含读/Dead 的 unreachable 块不是 sink」——否则跳过范围可能被悄悄放大。

## 7. 备注
- 本轮未改动 lowering/临时槽；R2 试过的「临时槽 `stmt_dead`」在本轮 sink 跳过 + 分块位集之后**可能**有收益（临时槽提前 dead → 链上只留 1 个结果临时槽跨块、位集可再缩），但需重做 lowering 风险与验证，留后续轮评估；本轮以 verify.rs 内两条算法改进拿到 ≈1.95×。
