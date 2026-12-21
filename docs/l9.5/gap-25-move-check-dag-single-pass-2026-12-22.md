# GAP-25 P0：**`move_check` 无环 CFG 单遍（拓扑序）快速路径**（两遍→单遍；readall 40k moves 段 0.416→**0.233s** ≈1.79×）——readall 40k `--check` 2.08–2.23s → **1.90–1.99s**（中位 ≈1.92；≈1.12×；B3 起点 18.95s → **≈10.0×**）、readall 4k 0.27–0.28s、H3 100k-lines 2.27→2.02s；`move_borrow.rs` 2→3；测试 1735→1736；H3 仍过

> 台账：**B3** `docs/l9.5/mainline-40-rounds-2026-12-21-b3.md` R16；起点 HEAD `bea4df2d`（B3-R15 收口）。
> 性质：**GAP-25（P0 编译器正确性/性能）**——B3-R15 后 readall 40k 2.08–2.23s；段：parse 0.192、check 0.279、lower 0.436、verify1 0.200、borrow 0.081、**moves 0.416**、dce 0.059、verify2 0.003。本轮定位 **moves 0.416s**：`crates/l-borrow/src/move_check.rs` 的 `check_fn` 对**每个函数都跑两遍** `transfer`——① 不动点（worklist + `report=None`），② 报告重放（`report=Some`，0..n 每块再跑一次）；readall main 是纯链式 DAG（40k 块，无回边），两遍 = **80k 次 transfer**（≈320 万条语句检查）。**无环 CFG 单遍（拓扑序）**：入口 = 前驱 out 的并集，拓扑序一遍即得最小不动点；报告与不动点合并 → 每块只 `transfer` 一次；有环（回边/自环/不可达环）→ 回退旧两遍。**语义不变**（诊断集合相同；诊断顺序按块号收集后统一追加，与旧「报告重放 0..n」同序）。**编译器轮（P0）→ D91 全量门 + 完整 conformance**。
> 诊断码仍 **102**（零新码）；内建名仍 **32 行**；**测试 1735 → 1736（+1：`move_borrow.rs` 2→3）**；bins 仍 129；文法仍 69/95/17。

## 1. 背景（R15 后：moves 段 0.416s 是最大段）

- R15 后 readall 40k 2.08–2.23s；段：parse 0.192、check 0.279、lower 0.436、verify1 0.200、borrow 0.081、**moves 0.416**、dce 0.059、verify2 0.003。
- `move_check::check_fn`（`crates/l-borrow/src/move_check.rs`）结构：
  - 先建 `flag_roots`/`field_flags`/`flag_true`（drop 标志守卫；readall 无）；
  - **不动点**：`entry[0]=Some(∅)`；worklist 弹出块 → `transfer(f, bi, state, None)` → `out` 传播给后继（`entry[succ]` 取并入集；变长则入队）；
  - **报告重放**：`for bi in 0..n`：`entry[bi]` 有值 → `transfer(f, bi, state, Some(diags))`（再跑一遍同样语句）。
- readall main：40k 块纯链（无环；panic 块不可达）；`Moved` 始终为空（全 i64/Copy，无 move/drop）；每次 `transfer` 逐语句 `place_key`/`is_moved`/`check_place`/`needs_drop` 等。两遍 ≈ 80k 次 transfer ≈ 320 万条语句检查 → **moves 0.416s**。
- 无环时：may-moved 最小不动点 = 按拓扑序「入口 = 前驱 out 的并集」一遍即得（无回边，无需重算）；且报告重放用的就是这些最终入口态 → 两遍可合并为一遍。

## 2. 实现（B3-R16；`crates/l-borrow/src/move_check.rs` 单文件）

1. **`fn dag_order(f: &MirFn) -> Option<Vec<usize>>`**（新）：
   - 扁平 CSR 边表（`succ_count`/`succ_off`/`succ_flat` + `cursor`；避免每块 `Vec` 分配）；边来自 `Goto`/`SwitchInt`（targets + otherwise）；重复边按次数计；越界 target 忽略（与 `successors()` 同口径）；
   - Kahn：`indeg` + 初始 `ready = [i | indeg[i]==0]`（升序）+ 队列（`Vec` + `head`）；逐边减 indeg；
   - `order.len() == n` → `Some(order)`（DAG；含不可达块）；否则 `None`（有环/自环/不可达环）。
2. **`check_fn` 快速路径**（在 flag 守卫表构造之后、旧 worklist 之前）：
   ```rust
   if let Some(order) = dag_order(f) {
       let mut entry: Vec<Option<Moved>> = vec![None; f.blocks.len()];
       entry[0] = Some(HashSet::new());
       let mut per_block: Vec<(usize, Vec<Diagnostic>)> = Vec::new();
       for bi in order {
           let Some(state) = entry[bi].clone() else { continue; };
           let mut blk_diags: Vec<Diagnostic> = Vec::new();
           let out = transfer(f, bi, &state, types, Some(&mut blk_diags));
           if !blk_diags.is_empty() { per_block.push((bi, blk_diags)); }
           for succ in successors(&f.blocks[bi].terminator) {
               let mut out_s = out.clone();
               if let Some(guards) = flag_true.get(succ) { apply_flag_guards(&mut out_s, guards); }
               match &mut entry[succ] {
                   None => *slot = Some(out_s),
                   Some(old) => { old.extend(out_s.iter().cloned());
                                  if let Some(guards) = flag_true.get(succ) { apply_flag_guards(old, guards); } }
               }
           }
       }
       per_block.sort_by_key(|(bi, _)| *bi);
       for (_, ds) in per_block { diags.extend(ds); }
       return;
   }
   ```
   - 后继入口态：首个前驱 → `out_s`（已按该后继的 flag 守卫修正）；已有 → `extend` 并入 + 再应用守卫（与旧不动点同一「extend→守卫」序列）；
   - 诊断：每块收集到 `blk_diags`，最后按块号排序追加 → **与旧报告重放 0..n 的诊断顺序一致**；
   - 不可达/未达块 `entry[bi] == None` → 跳过（与旧报告重放同）。
3. **旧两遍路径不变**（有环/自环）：worklist 不动点（`report=None`）+ 0..n 报告重放（`report=Some`）。
4. **未改**：`transfer` 全部语义（move/borrow/use-after-move/double-drop/字段路径/`#*` 动态下标/Box 自有解引用/flag 守卫/Partial move reinit）、`place_key`/`paths_overlap`/`seg_eq`/`is_moved`/`mark_place_moved`/`derefs_borrowed_place`、`successors`、`flag_roots`/`field_flags`/`flag_true` 构造、诊断码/文案/span、`check_moves` 入口。

## 3. 正确性（DAG 单遍 ≡ 旧两遍）

- **不动点唯一性**：DAG 上 may-moved 传递函数单调；按拓扑序处理，每块在**全部前驱处理完后**才处理（Kahn 保证）；`entry[v] = ∪_{u→v} (guard_v(out(u)))` 即最小不动点（无回边 → 无需迭代）。旧 worklist 自入口出发同样收敛到该唯一并集（重复入队直到不变）。
- **入口态一致**：`entry[0]=∅` 固定；不可达块 `entry=None`（旧 worklist 从 0 出发不达；报告重放跳过 None）→ 单遍同样跳过。有「不可达块 → 块」边时不产生环（否则 `None`→回退）；不可达前驱 `entry=None` 被跳过，不影响目标（旧实现同样不传播）。
- **flag 守卫序列**：`extend` 后立即 `apply_flag_guards`；旧不动点对同一后继每次并入后也重施守卫；守卫是「清除整根/字段子树」的幂等删减，最终集合 =（∪ 前驱 out）\ 守卫键；单遍最后处理完所有前驱后的状态与旧收敛态相同（本步先 extend 再守卫；与旧重复「extend→守卫→长度不变即停」的终态一致）。
- **诊断**：每块 `transfer` 的 `report=Some` 在**最终入口态**上执行一次 → 与旧报告重放逐块等价；按块号收集排序 → 顺序同旧（0..n）。
- **有环**：`dag_order` 返回 `None` → 原两遍路径原样执行（loop 的 `while`/`for`/回边、不可达自环等全走旧路径）。
- **测试**：`crates/lanc/tests/move_borrow.rs` 2→**3**：新 `move_check_dag_and_cyclic_cfg_paths`——① 直线（DAG）`let t = s; let u = s` → exit 1 + `E-USE-AFTER-MOVE`；② 循环（`while i < 2` 内有回边 → 旧两遍）`let t = s` → exit 1 + `E-USE-AFTER-MOVE`；③ 直线合法移动+`drop` → exit 0；既有 move/field/nll/closure/checks 等全过；回归 72 行/1097 passed/0 failed/1 ignored（crates 6 个 + lanc 30 定向，含 `move_out_of_ref` 2）。

## 4. 性能证据（readall；单机 Windows debug；`--check`）

| 场景 | B3 起点 | B3-R10 | B3-R14 | B3-R15 | **B3-R16** | 相对 B3 起点 |
|---|---|---|---|---|---|---|
| readall 4k | 0.62s | 0.34s | 0.32s | 0.28–0.30s | **0.27–0.28s** | ≈2.2× |
| readall 40k | 18.95s | 2.93–2.94s | 2.34–2.39s | 2.08–2.23s | **1.90–1.99s**（中位 ≈1.92） | **≈10.0×** |
| moves 段（40k） | — | — | 0.403s | 0.416s | **0.233s**（另次 0.230） | ≈1.79× |

- readall 40k 实测：1.90/1.90/1.90/1.90（首轮干净批）+ 1.91/1.99/1.92/1.94（次轮；无并发）= 8 次，**1.90–1.99s**，中位 ≈1.92s；`--check` exit 0；readall 4k：0.27×3 + 0.28×3 = **0.27–0.28s**。
- readall 40k 累计阶段（`MAN_PHASE_TIME=1`；累计 mark → 段 = 本次 − 上次；两次一致）：parse 0.197–0.211、check 0.286–0.315、lower 0.718–0.753（**段 0.432–0.438**）、verify1 0.915–0.955（**段 0.197–0.202**）、borrow 0.996–1.040（0.081–0.085）、**moves 1.229–1.270（段 0.233–0.230；R15 0.416）**、dce 1.285–1.328（段 0.056–0.058）、verify2 1.288–1.330（0.002–0.003）。
- 归因：moves 段 0.416→0.233（−0.183s，≈1.79×；transfer 次数 80k→40k）；readall 总耗时 2.08–2.23→1.90–1.99（−0.18～0.24s，≈−10%）；其余段不变。
- H3（B3-R16 后）：100k-lines **2.02s**/253.5MB（R15 2.27s）；10k-fn 1.43s/187.0MB；10k-fields 0.22s/4.7MB；200-deep 0.22s exit1；many-blocks-4k 0.45s/54.3MB；H3 STRESS PASSED。
- 下一步候选（如实）：**lower 0.432–0.438**（1.6M 语句发射/临时槽；现最大段）、**check 0.286–0.315**、**parse 0.197–0.211**、**moves 0.233**（transfer 内仍逐语句 `place_key`/`is_moved` 扫描 + 两遍的 cyclic 情形未变）、verify1 0.197–0.202（liveness 131ms + 验证循环 ~65ms）；readall 仍合成最坏例（320k 局部/40k 块）；单机 Windows debug；未 release/Linux/夜间 `-Hours 8`/多机/parser 等价/`entry_alloca` 全槽类。

## 5. 测试 / 门 / 提交（回填）
- 测试数：1735 → **1736**；`move_borrow.rs` 2→3；诊断码 **102**；内建名 **32 行**；文法 69/95/17；bins 129。
- H3（B3-R16 后）：10k-fn 1.43s/187.0MB；10k-fields 0.22s/4.7MB；100k-lines 2.02s/253.5MB；200-deep 0.22s exit1；many-blocks-4k 0.45s/54.3MB；H3 STRESS PASSED。
- precheck（D91 P0 轮：1 次通过）——2026-12-22 06:41:14–06:46:42（≈328.3s；开跑 HEAD `bea4df2d`（B3-R15 收口）+B3-R16；`CARGO_INCREMENTAL=0`）：musl 0、crates 0、lanc 定向 0（71 行/**1095** passed/0 failed/1 ignored：`l-mir/verify` **26**、`move_borrow` **3**、`method_receiver` 2、`closure_owned_capture` 7、`const_strings` 18、`checks` 384/1 ignored、`dap` 107 等；未含 conformance 15）、clippy 0、fmt 0、evidence-counts 0（`EVIDENCE COUNTS OK`）。
- **官方门尝试 1 通过（稳定树；2026-12-22 06:46:42–06:57:51，≈668.9s；开跑 HEAD `bea4df2d`（B3-R15 收口；树含 B3-R16 未提交改动；D91 门中 → 窗内无提交 `bea4df2d..HEAD` 空）**：**exit 0 / 1736 passed / 0 failed / 6 ignored / 146 行 / 668.9s / `QUALITY GATE PASSED` / 门后孤儿 0**；fmt 0、clippy 0、Linux musl 过；QEMU boot smoke + H1 fuzz；`l-mir/verify` **26**、`move_borrow` **3**、`method_receiver` 2、`closure_owned_capture` 7、`const_strings` 18、`checks` 384/1 ignored、`box_heap` 7、`box_field_move` 6、`borrow_soundness` 44、`replace_swap` 4、`for_borrow` 4、`move_out_of_ref` 2、`array_elem_flags` 14、`array_init` 2、`init_flow` 10、`tuple_syntax` 6、`tuple_struct` 2、`real_bench` 5、`conformance` 15（完整）、`grammar_contract` 5、`nll` 2、`cli` 64、`dap` 107 等；`evidence counts` 门内 `EVIDENCE COUNTS OK`。**P-51**：窗内无提交（`bea4df2d..HEAD` 空）→ 无需 P-51 重跑（门即稳定树）；**最终 1736 = 门 1736 + 0**（R15 1735 + `move_borrow` +1）。**D91 实测**：precheck 1 次通过 + 门 1 次；无失败/flake；门 668.9s（~11.1min）。
- **P-51**：窗内无提交（`bea4df2d..HEAD` 空）→ 无需 P-51 重跑（门即稳定树）；见上。
- 最终：**1736 = 门 1736 + 0**；**提交**：**`ffed6d3e`**（`crates/l-borrow/src/move_check.rs` DAG 单遍、`crates/lanc/tests/move_borrow.rs` 2→3、`evidence-counts.json`（tests 1740）、B3-R16 证据、P-125、21 §358、22 GAP-25、17 编译器正确性行、三环 GL-09 GAP-25 行、B3 台账、B2 台账 `move_borrow` 声明 + 状态提交）；**门后孤儿 0**；**下一轮 B3-R17 自动开始**。

## 6. 边界（如实）与后续
- **本轮范围**：`crates/l-borrow/src/move_check.rs` 的 `dag_order` + `check_fn` DAG 单遍快速路径；新 `move_borrow.rs` 测试 1 个；有环 CFG 仍旧两遍（未优化）。
- **未做/边界**：有环函数（含 `while`/`for`/回边/不可达自环）仍两遍 transfer；`transfer` 内 `place_key`/`is_moved`/`check_place` 的逐语句开销未动（`Moved = HashSet<MoveKey>`/`place_key` Vec 路径）；`lower`/`check`/`parse`/`verify1` 未动；readall 仍合成最坏例；版本/平台边界同上（单机 Windows debug；未 release/Linux/夜间 soak/多机/parser 等价/`entry_alloca` 全槽类；未做形式化）。
- 仍缺（D90 全部 1.0 必做）：GAP-25 余项（readall 继续：lower/check/parse/moves（有环）/verify1、临时槽生命周期、liveness transfer 稀疏/持久；夜间 `stress-h3-soak.ps1 -Hours 8` 实跑归档、Linux 宿主原生全量、多机/RSS、parser 形式等价、`entry_alloca` 全槽类、H2 长期）；GAP-03 余项（FnOnce、方法 auto-mutation 余项、`*r` 引用 T/更广自别名、自定义迭代器、`&mut` match/`if let` 绑定、线程/锁/SMP/litmus、泛型 move/`Vec` 元素级 move、Drop trait、条件分支流敏感、`Shared` 引用 T）；GAP-07 余项（映射/权限/页表校验、`cap_revoke_all(domain)`、`validate`/EFAULT、故障处理、TOCTOU、页表隔离/CR3、CoW/在途 DMA、MMIO 解映射、跨包域检查、syscall 边界自动转换等；注：`user_slice_addr`/重叠检测/32 位上限已由新批 R13/R37/R38 实现，22 行「仍缺」文本陈旧待清理）；GL-11c 余项（HashMap 其他键值/`Entry`/`for`/`try_with_capacity`、`Box<HashMap>` for/Entry、`vec_try_with_capacity`、std/async/TLS/threads、allocator/Region/PlatformSpec）；GAP-28 余项（位域/寄存器布局 OQ-U-05、const 泛型 OQ-U-06、`const fn` 长度位置、枚举内指针/函数指针载荷、闭包/条件函数指针初值、`const fn` 内 const 指针/函数指针调用、`const` 聚合里的指针）；GL-04f/GAP-19 余项（`if let`/`while let`/`let ... else` 等）；GL-11a/b/d/f–k、GL-08/09/10、手册/dogfood/契约、COMMON-01。
- **GAP-25 仍 🟡**（B3-R1/R5/R6/R9/R10/R11/R14/R15/R16 九刀：readall 40k 18.95→1.90–1.99s ≈10.0×；夜间 soak/Linux 宿主/多机/parser 等价/临时槽生命周期/lower/check 继续仍在）；GAP-03、GL-11c/GAP-30、GAP-07、GAP-28、GAP-19/GL-04f 仍 🟡；Gate-L 未过、无发布；诊断码 **102**；测试 **1736**；bins **129**；文法 69/95/17。
- **落点/经验**：① **数据流分析先看 CFG 有没有环**：无环时最小不动点在拓扑序**一遍**即得——不动点与报告重放可合并，`transfer` 次数直接减半（readall 80k→40k；moves 0.416→0.233s ≈1.79×；readall 2.1→1.9s）；有环回退旧两遍，零语义风险；② **Kahn 用扁平 CSR**（`succ_count`/`succ_off`/`succ_flat`）避免每块 `Vec` 分配；重复边按次数计；`order.len()==n` 才认 DAG（不可达环也会让 Kahn 卡住 → 回退）；③ **诊断顺序**：单遍按拓扑序跑会改变诊断顺序 → 每块收集 `blk_diags` 后按块号排序追加，与旧报告重放 `0..n` 同序（测试/契约依赖顺序时安全）；④ **flag 守卫**：并入后重施守卫（`extend` → `apply_flag_guards`），单遍终态与旧收敛态一致（守卫是幂等删减）；⑤ 新测试同时钉 DAG 与有环两路径（`move_check_dag_and_cyclic_cfg_paths`：直线误用、循环内误用、直线合法）；⑥ 回退路径（cyclic）性能未变；下轮候选：lower 0.432–0.438（最大段）、check 0.286–0.315、parse 0.197–0.211；⑦ 测性能避开并发（回归/门/watcher）。

## 7. 备注
- 同轮只动 `crates/l-borrow/src/move_check.rs`（`dag_order` + DAG 单遍）与 `crates/lanc/tests/move_borrow.rs`（+1 测试）；lowering/verify/dce/codegen/诊断码/内建名零改动；未改 R14/R15 的 liveness/DCE 优化与 R10/R11/R9 的 worklist/CSR/覆盖表。
