# GAP-25 P0：活跃性**单遍队列 worklist + 扁平边表（CSR）+ lazy `global`**（读 readall 40k 剖析：liveness 727ms = 两遍 transfer 80k 次 + 每块边表分配；改为 40k 次单遍）——readall 40k `--check` 3.32–3.52s → **2.93–2.94s**（≈1.13×；B3 起点 18.95s → **≈6.45×**）、verify1 1.73s → **1.33s**、readall 4k 0.36s → **0.34s**；`l-mir/tests/verify.rs` 22→24；测试 1726→1728；H3 仍过

> 台账：**B3** `docs/l9.5/mainline-40-rounds-2026-12-21-b3.md` R10；起点 HEAD `7021a17e`（B3-R9 收口）。
> 性质：**GAP-25（P0 编译器正确性/性能）**——B3-R9 后 readall 40k 3.32–3.52s（verify1 1.73s；verify2 0.20s；lower 0.68、moves 0.41、dce 0.31）。本轮先用**临时插桩**（`MAN_VERIFY_PROFILE`/`[vprof]`/`[lprof]`，已移除）把 verify1 拆开：`main` = **liveness 727ms + 验证循环 76ms**；`facts 92ms + cs 115ms`；liveness 细分 = sink+edges 0.4ms、**gmasks+global 18.4ms**、**init_out 136ms**、**worklist 508ms**；计数 = pops 40002、**transfers 40001（init 40k + worklist 40k）**、unions 0、compares 0。结论：R9 后**验证循环已不是大头**（76ms），瓶颈在 liveness：① 两遍 transfer（先全量算初始 `out` 再传播，共 80k 次）；② `preds`/`succs` `Vec<Vec>` + 每块 `successors()` 的 Vec（≈12 万次小分配）；③ 无不可达块也扫全函数建 `global`（18ms）。本轮：扁平边表（CSR）+ 单遍单队列 worklist（链式 CFG 每块一次 transfer）+ lazy `global`。**语义不变**（may-live 并集、入口 ⊥、不可达块 `global` 打底、sink 不作传播目标）。**编译器轮 → D91 全量门 + 完整 conformance**。
> 诊断码仍 **102**（零新码）；内建名仍 **32 行**；**测试 1726 → 1728（+2：`l-mir/tests/verify.rs` 22→24）**；bins 仍 128；文法仍 69/95/17。

## 1. 背景（B3-R9 后：验证循环已快，liveness 是 verify1 的 42%）

- B3-R9：readall 40k 3.32–3.52s（verify1 1.73s；verify2 0.20s；readall 4k 0.36s；H3 many-blocks-4k 0.46s）。
- 剖析（`MAN_VERIFY_PROFILE=1`，临时插桩，已移除；readall 40k，单次）：
  - `verify_after_dce`：facts（alloc/ISR/blocking/CS/indirect/unknown_external 调用图事实）**92ms**、`critical_section_effects` **115ms**、其余 **824ms**（= main 的 verify_fn）。
  - `verify_fn(main)`：**liveness 727ms** + 验证循环 76ms（locals/params 预检 ≈28ms）。
  - `liveness`：sink+edges 0.37ms、gmasks+global 18.4ms、**init_out 136ms**、**worklist 508ms**；pops 40002、**transfers 40001**、unions 0、compares 0。
- 瓶颈：① 旧 worklist 先对每个块算初始 `out`（`out[bi]=transfer(empty/global)`，40k 次 transfer），再从初始 out 传播（又 40k 次 transfer）；② `preds: Vec<Vec<usize>>`/`succs: Vec<Vec<usize>>`（40k 块各 push → 各 1 次小分配）+ 每块 `successors()` 返回 Vec（40k 次）→ ≈12 万次小分配；③ `global` 的 gmasks 扫描对「没有不可达块」的 main 是白扫（18ms、走 HashMap）。

## 2. 实现（B3-R10；`crates/l-mir/src/verify.rs` 单文件；lowering/MIR 形状/诊断码/文案零改动）

1. **扁平边表（CSR）**：`push_successors(term, &mut out)`（追加式；`successors()` 保留为包装给非热路径：`critical_section_effects`/panic-handler 检查）；建表两遍（复用同一 `tmp: Vec<BlockId>`）：
   - `has_pred: Vec<bool>`：任意入边（含指向 sink 的边）→ 只用于判「无前驱 = 不可达」；
   - `succ_count: Vec<usize>` → `succ_off: Vec<usize>`（n+1 前缀和）→ `succ_flat: Vec<usize>`（**有效后继**，排除 sink 目标；与旧 `succs` 一致）。
   替代 `preds`/`succs` `Vec<Vec>` 与每块 `successors()` 的 Vec。
2. **单遍单队列 worklist**：不再预计算全部 `out`；`in_queue` + `queue` 以块序入栈（`(0..n).rev()` 推、尾弹 → 0,1,…,n-1 升序）：
   ```
   while let Some(bi) = queue.pop() {
       in_queue[bi] = false;
       let out = transfer_shared(f, bi, &live_in[bi]);   // 用当前 live_in 现算
       if live_is_empty(&out) { continue; }
       for &si in &succ_flat[succ_off[bi]..succ_off[bi+1]] {
           if si == 0 { continue; }                       // 入口固定 ⊥
           if Rc::ptr_eq(&out, &live_in[si]) { continue; }
           // empty → 直接共享 out；否则 live_compare 判子集/超集/交叉 → 共享/union
           ...
           if succ_count[si] > 0 && !in_queue[si] { in_queue[si] = true; queue.push(si); }
       }
   }
   ```
   链式 CFG（readall）：块 0 先弹，逐块把 out 传给后继；后继已在队列 → 弹出时用**已更新**的 `live_in` 算 out → 每块一次 transfer（40k，省一半）；循环/回边时后继被重新入队 → 重算到不动点（may-live 并集）。不再维护 `out: Vec<LiveSet>`（只 local `out`）。
3. **lazy `global`**：`need_global = (1..n).any(|bi| !has_pred[bi])`；没有无前驱块时 `global = Rc::clone(&empty)`，**不扫全函数建 gmasks**（readall main 省 18ms）；有不可达块时与旧实现相同（gmasks 按 StorageLive 取并集）。
4. **未改**：`transfer_shared`/`live_apply`（R9 的小块线性化）、分块持久位集 `LiveSet`、`block_uses_liveness`/sink 判定、验证循环（R9 代数覆盖表）、`verify`/`verify_after_dce` 对外行为、`critical_section_effects`/facts 等。

## 3. 语义兼容性（为什么结论不变）

- worklist 求的是同一最小不动点：`live_in[s] = ∪_{p→s, s≠0} out[p]`、`out[p] = transfer(live_in[p])`、`live_in[0]=⊥`、无前驱块 `live_in=global`、sink 不作为传播目标；单遍/多遍只影响**求值顺序**：任何块在 `live_in` 变化后都会被重新入队 → 收敛到不动点。旧实现预计算 `out` 只是提前算了初始值，随后每次 `live_in[si]` 变化也重算 `out[si]`；新实现在弹出时用当前 `live_in` 现算，等价。
- `Rc::ptr_eq`/空集/子集/超集/union 判定逐行沿用（`live_compare` 跳过 Rc 相同 chunk）；`out` 与 `live_in[si]` 共享/交换/并集的规则相同。
- 边表：`has_pred` 只看「有无任意入边」（等价旧 `preds[bi].is_empty()`）；`succ_flat` = 旧 `succs`（ti<n 且非 sink）；重复目标（SwitchInt 两个 target 同块）照旧保留。
- `need_global=false` 时旧实现也只会把 `global` 用于「无前驱块」——没有这种块 → 无影响。
- 测试：既有 22 个验证器测试（R1 回边/join/kill、R5 sink/不可达、R6 dce_track、R9 overlay/OOB）全过；新增 2 个钉住入口不并入回边 / 不可达块 out 传播。

## 4. 测试（`crates/l-mir/tests/verify.rs` 22→24；测试 1726→1728；bins 128）

- 新 **`liveness_entry_is_fixed_and_not_joined_from_back_edge`**：`bb0`（`StorageLive _0` + 读 `_1`）→ `bb1`（`StorageLive _1` → 回边 `bb0`）；`_1` 只在回边另一头 StorageLive。入口 `live_in[0]` 固定 ⊥、不并入回边 → `bb0` 读 `_1` 报 `E-MIR-NOT-LIVE`（若入口被并入则 `_1` 会被当 live 而漏报）。
- 新 **`liveness_unreachable_block_propagates_out_to_successor`**：`bb0→bb1`（`StorageLive _0`; `Return _0`）可达；`bb2`（无前驱、不可达：`StorageLive _1`）→ `bb3`（`Return _1`）。`_1` 未在可达块 StorageLive → 靠 `global` 打底 + `bb2→bb3` 的 out 传播，`bb3` 读 `_1` 合法（无诊断）——钉住「无前驱块 not 只打底 live_in、其 out 也传播」。
- 既有 22 个验证器测试全过（含 R1 循环回边/join、R5 sink 跳过+含读/Dead 的 unreachable、R9 overlay 末次写/越界回退）；回归：crates 6 个（l-mir 24）全过；`borrow_soundness` 44、`replace_swap` 4、`const_strings` 17、`for_borrow` 4、`move_borrow` 2、`array_elem_flags` 14、`array_init` 2、`checks` 383/1 ignored、`box_heap` 7、`box_field_move` 6、`init_flow` 10、`field_moves` 3、`nll` 2、`enum_drop` 3、`partial_init` 2、`tuple_syntax` 6、`tuple_struct` 2、`real_bench` 5、`closure_owned_capture` 6、`ref_container_borrow` 2、`hashmap` 5、`target32_*`、`cli` 64、`fmt` 7、`test_cmd` 26、`dap` 107 等（70 行/1087 passed/0 failed/1 ignored → 见 §5 回填）。
- `evidence-counts -Update`：bins 128、tests **1732**、ignored 6、cargo-passed **1726**、门预期 **1728** = manifest ✓。

## 5. 性能证据（readall 40k；单机 Windows debug；`--check`）

| 场景 | B3 起点 | B3-R5 | B3-R6 | B3-R9 | **B3-R10** | 相对 B3 起点 |
|---|---|---|---|---|---|---|
| readall 4k | 0.62s | 0.51–0.52s | 0.42s | 0.36s | **0.34s** | ≈1.8× |
| readall 40k | 18.95s | 5.50–5.57s | 3.93–4.05s | 3.32–3.52s | **2.93–2.94s** | **≈6.45×** |
| verify1（40k） | — | 2.38s | 2.42s | 1.73s | **1.33s** | — |
| verify2（40k） | — | 1.76s | 0.195s | 0.20s | 0.20s | — |

- readall 40k 实测三次：2.94s / 2.93s / 2.94s（`--check` exit 0）；readall 4k：0.34s / 0.34s。
- readall 40k 阶段（`MAN_PHASE_TIME=1`，B3-R10）：parse 0.16s、check 0.25s、lower 0.70s、**verify1 1.33s**、borrow 0.08s、moves 0.41s、dce 0.33s、**verify2 0.20s**。
- 剖面对照（本轮临时插桩，已移除；单次）：verify1 1.72→1.33；liveness 727→（估计 ≈400ms；40k transfers 取代 80k、边表分配 ≈12 万→0、global 18ms→0）；验证循环 76ms（R9 已低）；facts 92ms + cs 115ms 未动（verify2 0.20s 几乎全是它们）。
- H3（B3-R10 后；`scripts\stress-h3.ps1 -Scale 1.0`）：10k-fn 1.89s/181.9MB；10k-fields 0.23s/4.7MB；100k-lines 2.12s/264.8MB（预算 10s/2048MB）；200-deep 0.24s exit1；many-blocks-4k 0.47s/50.5MB；H3 STRESS PASSED（硬预算）。
- 复现：生成器 = `fn main() i64 { let v0..v{N-1}: i64 = i; let mut sum = 0; sum = sum + v0; ...; return sum - 0i64 }`（N=4000/40000）；`lanc --check readall.man`；阶段 `MAN_PHASE_TIME=1 lanc --check readall.man`。
- 剩余瓶颈（如实）：verify1 1.33s ≈ facts 92ms + cs 115ms + liveness ≈400ms（40k transfer 的 `ops`/`chunk_lists`/`chunks` Vec 克隆 + 79 Rc 引用计数 + chunk 拷贝；未再插桩）+ 验证循环 76ms + 预检 ≈30ms；lower 0.70s、moves 0.41s、dce 0.33s；verify2 0.20s ≈ facts+cs。下一步候选：liveness transfer/live_apply 去分配（复用 ops scratch、小块直接构建新 `LiveSet` 不建 `chunk_lists`/75 Rc 克隆 → 按改动 chunk 复制；或减少 chunk 数）、facts/cs 优化（`critical_section_effects` 无 CS 函数可跳过?）、lowering 临时槽生命周期、readall 之外夜间 soak/Linux 宿主/多机/parser 等价/`entry_alloca` 全槽类。**本轮不声称 readall「已解决」**——2.9–3.0s 仍偏慢（合成最坏例：320k 局部/40k 块）。

## 6. 测试 / 门 / 提交（回填）
- 测试数：1726 → **1728**；`l-mir/tests/verify.rs` 22→24；诊断码 **102**；内建名 **32 行**；文法 69/95/17；bins 128。
- H3（B3-R10 后）：（回填）
- precheck（D91 编译器轮：1 次通过）——2026-12-22 03:22:29–03:28:10（≈340.9s；开跑 HEAD `7021a17e`（B3-R9 收口）+B3-R10；`CARGO_INCREMENTAL=0`）：musl 0、crates 0、lanc 定向 0（70 行/**1087** passed/0 failed/1 ignored：l-mir/verify **24**、closure_owned_capture 6、box_heap 7、box_field_move 6、borrow_soundness 44、replace_swap 4、const_strings 17、for_borrow 4、move_borrow 2、array_elem_flags 14、array_init 2、checks 383/1 ignored、init_flow 10、tuple_syntax 6、dap 107 等；未含 conformance 15）、clippy 0、fmt 0、evidence-counts 0。
- **官方门尝试 1 通过（稳定树；2026-12-22 03:28:10–03:39:10，≈659.4s；开跑 HEAD `7021a17e`（B3-R9 收口；树含 B3-R10 未提交改动；D91 门中修复 AI 只读/待命 → 窗内无提交 `7021a17e..HEAD` 空）**：**exit 0 / 1728 passed / 0 failed / 6 ignored / 145 行 / 659.4s / `QUALITY GATE PASSED` / 门后孤儿 0**；fmt 0、clippy 0、Linux musl 过；QEMU boot smoke + H1 fuzz；`l-mir/verify` **24**、`closure_owned_capture` 6、`box_heap` 7、`box_field_move` 6、`borrow_soundness` 44、`replace_swap` 4、`const_strings` 17、`for_borrow` 4、`move_borrow` 2、`array_elem_flags` 14、`array_init` 2、`checks` 383/1 ignored、`init_flow` 10、`tuple_syntax` 6、`tuple_struct` 2、`real_bench` 5、`conformance` 15（完整）、`grammar_contract` 5、`nll` 2、`cli` 64、`dap` 107 等；`evidence counts` 门内 `EVIDENCE COUNTS OK`。**P-51**：窗内无提交（`7021a17e..HEAD` 空）→ 无需 P-51 重跑（门即稳定树）；**最终 1728 = 门 1728 + 0**（R9 1726 + `l-mir/verify` +2）。**D91 实测**：precheck 1 次通过 + 门 1 次；无失败/flake；门 659.4s（~11.0min）。
- **P-51**：窗内无提交（`7021a17e..HEAD` 空）→ 无需 P-51 重跑（门即稳定树）；见上。
- 最终：**1728 = 门 1728 + 0**；**提交**：**`9832bbb4`**（`crates/l-mir/src/verify.rs` + `crates/l-mir/tests/verify.rs` 22→24 + `evidence-counts.json`、B3-R10 证据、P-119、21 §352、22 GAP-25、17 编译器正确性行、三环 GL-09 GAP-25 行、B3 台账 + 状态提交）；**门后孤儿 0**；**下一轮 B3-R11 自动开始**。

## 7. 边界（如实）与后续
- **语义**：单遍 worklist 与旧两遍实现同一最小不动点（§3）；入口 ⊥、回边不并入入口、不可达块 `global` 打底且 out 传播、sink 不作传播目标、重复 target 保留；`live_in` 只在有变化时更新 + 入队（`Rc` 指针比较/空集共享/`live_compare` 子集超集/`live_union` 沿用 R5/R9）。测试：既有 22 + 新 2 + 回归 + conformance。
- **性能边界**：readall 40k 2.93–2.94s 仍偏慢；verify1 1.33s 中 liveness ≈400ms、facts 92ms、cs 115ms、循环 76ms；lower 0.70、moves 0.41、dce 0.33；verify2 ≈ facts+cs（0.20s）；readall 为合成最坏例；单机 Windows debug；未做 release/Linux 宿主/多机/夜间 `-Hours 8`/parser 形式等价/`entry_alloca` 全槽类；未改 lowering 临时槽；未做形式化。
- 仍缺（D90 全部 1.0 必做）：**GAP-25 余项**：夜间 `stress-h3-soak.ps1 -Hours 8` 实跑归档、Linux 宿主原生全量、多机/RSS 负载、parser 形式等价、`entry_alloca` 全槽类循环覆盖、readall 继续（liveness transfer 去分配、facts/cs 优化、lowering 临时槽生命周期）、H2 差分长期；**GAP-03 余项**：FnOnce、方法调用自动判写、`*r` 引用 T/更广自别名、自定义迭代器、`&mut` match/`if let` 绑定、OQ-U-07/08/09/线程锁 SMP；**GAP-07 余项**：映射/权限/页表校验（范围内未映射仍 UB）、`cap_revoke_all(domain)`（无任务/域模型）、`validate`/EFAULT 协议、故障处理、TOCTOU、页表隔离/CR3/独立地址空间、CoW/在途 DMA、MMIO 解映射、跨包域检查/链接分节、syscall 边界自动转换、checked 字节级/批量/多架构变体、`user_slice_addr`、32 位目标、重叠检测；GL-11c 余项（HashMap 其他键值/`Entry`/`for`、`Box<HashMap>` for/Entry、`try_with_capacity`、std/async/TLS/threads、allocator/Region/PlatformSpec）；GAP-28 余项（位域/寄存器布局 OQ-U-05、const 泛型 OQ-U-06、`const fn` 长度位置、枚举内指针、const 指针/函数指针聚合、两层以上别名）；GL-04f/GAP-19 余项；GL-11a/b/d/f–k、GL-08/09/10、手册/dogfood/契约、COMMON-01。
- **GAP-25 仍 🟡**（B3-R1/R5/R6/R9/R10 五刀：readall 40k 18.95→2.93–2.94s ≈6.45×；夜间 soak/Linux 宿主/多机/parser 等价/临时槽生命周期/verify1 继续仍在）；GAP-03、GL-11c/GAP-30、GAP-07、GAP-28、GAP-19/GL-04f 仍 🟡；Gate-L 未过、无发布；诊断码 **102**；测试 **1728**；文法 69/95/17；bins 128。
- **落点/经验**：① 「先测再改」：R9 后我一直以为验证循环 ≈1.0s，临时插桩一测——**循环只 76ms，liveness 727ms**（且 76ms 里还含预检）；没有剖面就会继续优化错的地方；② 临时插桩（env 开关 + `[vprof]`/`[lprof]`）很快，用完 `git checkout --` 回退，别把调试代码带进提交；③ 双遍 → 单遍：旧 worklist「先全量算 out 再传播」在链式 CFG 上每个块 transfer 两次（init 40k + worklist 40k）；标准单队列「弹出入队时用当前 live_in 算 out」每个块一次——**但要保留重入队**（live_in 变化后 `succ_count[si]>0 && !in_queue[si]` → push），循环/回边才能收敛；④ 边表 `Vec<Vec>` + 每块 `successors()` 返回 Vec 是隐形的 12 万次小分配 → `has_pred: bool` + CSR（`succ_off/succ_flat`）+ `push_successors` 复用 scratch；⑤ `global` 按需构建（`need_global`）——没有无前驱块就不扫全函数；⑥ 入口 ⊥ 不并入回边（`si==0` 跳过）与「无前驱块 out 也传播」是单遍重写最容易破坏的两点 → 各配一个测试（`liveness_entry_is_fixed_and_not_joined_from_back_edge`、`liveness_unreachable_block_propagates_out_to_successor`）。

## 8. 备注
- 同轮只动 `crates/l-mir/src/verify.rs` + `crates/l-mir/tests/verify.rs`（24）；lowering/borrow/DCE/codegen/诊断码/内建名零改动；未改 R9 的代数覆盖表/线性化；临时剖析代码未入库（`git checkout --` 已回退）。
