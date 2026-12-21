# GAP-25 P0：**DCE 读集合/可达块 `HashSet<u32>` → 位标记数组**（readall 40k：dce 段 0.322→**0.059s** ≈5.5×；100 万条赋值 ×5–8 次读标记的 SipHash 插入 → O(1) 数组写；`reachable` 同理）——readall 40k `--check` 2.34–2.39s → **2.08–2.23s**（中位 ≈2.13；≈1.11×；B3 起点 18.95s → **≈9.0×**）、readall 4k 0.32→**0.29s**、H3 10k-fn 1.67→1.43s；`l-mir/tests/verify.rs` 25→26；测试 1734→1735；H3 仍过

> 台账：**B3** `docs/l9.5/mainline-40-rounds-2026-12-21-b3.md` R15；起点 HEAD `30493d0e`（B3-R14 收口）。
> 性质：**GAP-25（P0 编译器正确性/性能）**——B3-R14 后 readall 40k 2.34–2.39s；段：parse 0.191、check 0.281、lower（段 0.436）、verify1（段 0.200）、borrow 0.081、**moves 0.403**、**dce 0.322**、verify2 0.003。本轮定位 **DCE 0.322s**：`crates/l-mir/src/dce.rs` 的 `read_locals`/`reachable_blocks` 用 `HashSet<u32>`；readall 40k 的 MIR（4008 块/4k、≈100 万条赋值/40k、≈320 万条语句/40k）每条约 5–8 次「读标记」→ **≈700 万次 SipHash 插入/查询**；改按 id 下标的 `Vec<u8>` 位标记（`mark`/`marked` 内联、越界忽略）→ 数组写 O(1)。**语义不变**（读集合/可达块/死赋值判据逐条等价；`is_dead_assign` 的 `read` 判据、`is_pure`、带投影写/副作用保护、`stmt_spans` 同步删、不动点循环均未改）。**编译器轮（P0）→ D91 全量门 + 完整 conformance**。
> 诊断码仍 **102**（零新码）；内建名仍 **32 行**；**测试 1734 → 1735（+1：`l-mir/tests/verify.rs` 25→26）**；bins 仍 129；文法仍 69/95/17。

## 1. 背景（R14 后：DCE 段 0.322s 是大头之一；readall MIR 形状）

- R14 后 readall 40k 2.34–2.39s；段：parse 0.191、check 0.281、lower 0.436、verify1 0.200、borrow 0.081、**moves 0.403**、**dce 0.322**、verify2 0.003。
- readall 40k MIR（`--emit-mir` 观察；4k 版：4008 bb / 148k 行 / `storage_live` 32k / `storage_dead` 32k / 赋值 ≈100k）：
  - 每个 `sum = sum + v_i` 一个块：`StorageLive` 5 个溢出检查临时槽（add/bitxor/bitxor/bitand/const/lt/not…）+ 算术 + `_4001 = _4030` + `switch`；40k 个块 → **≈320k `StorageLive`、≈100 万条 `Assign`、≈320 万条语句**；
  - DCE 的 `read_locals` 对每个可达块/每条语句调 `mark_place_write`/`mark_rvalue`（每个 `Assign` 约 5–8 次 `read.insert`）；`reachable_blocks` 亦按块 HashSet；
  - `dce_fn`：① 不可达块清理；② 循环 `read_locals` → 逐块 `is_dead_assign`；readall `removed_assigns=0` → 单轮。
- 旧 `HashSet<u32>`（SipHash）在 ≈100 万条赋值下：≈700 万次插入/查询 + `is_dead_assign` 的 `read.contains` → **DCE 0.322s**（readall 4k 上 dce 段 ~0.03s）。

## 2. 实现（B3-R15；`crates/l-mir/src/dce.rs` 单文件）

- `use std::collections::HashSet;` 删除；新增：
  ```rust
  type Flags = Vec<u8>;
  #[inline] fn mark(flags: &mut [u8], id: u32) { if let Some(slot) = flags.get_mut(id as usize) { *slot = 1; } }
  #[inline] fn marked(flags: &[u8], id: u32) -> bool { flags.get(id as usize).is_some_and(|v| *v != 0) }
  ```
- `reachable_blocks(f) -> Flags`：`seen = vec![0u8; f.blocks.len()]`；DFS 栈 `Vec<u32>`；`seen[bi] != 0` 判已访问；返回 `Vec<u8>`（`seen[bi] != 0` 即可达）。
- `read_locals(f, reachable: &[u8]) -> Flags`：`read = vec![0u8; f.locals.len()]`；遍历可达块；`mark_place_read/mark_place_write/mark_index_locals/mark_operand/mark_rvalue` 签名改 `&mut [u8]`，内部 `read.insert(x)` → `mark(read, x)`；`mark_index_locals` 按下标读；`Drop` 读 place；`SwitchInt` 判别式/`Return` 值读。
- `is_dead_assign(stmt, read: &[u8])`：`read.contains(&place.local.0)` → `marked(read, place.local.0)`。
- `dce_fn`：`reachable.contains(...)` → `reachable.get(i).copied().unwrap_or(0) != 0`；`read_locals(f, &reachable)`。
- **未改**：`is_dead_assign` 判据（裸局部、非投影、纯右值、未被读）、`is_pure` 全部保守规则（Call/Box/UserCopy/Atomic/Volatile/MMIO/Print/HashMap/Vec 写等一律不纯）、带投影写不删、`stmt_spans` 与语句同步删除、不动点循环（`removed == 0` 停）、`dce_track` 的 changed 判定、不可达块清理（`removed_blocks` 计数与 `stmt_spans` 清空）、`DceStats`、诊断码/文案。
- 稳健性：`mark`/`marked`/`get(i)` 对越界 id（畸形 MIR）**忽略**（旧 HashSet 会记入）；DCE 在 `verify1` 之后运行，畸形越界早已由验证器报出；正常 MIR id 必在 `locals`/`blocks` 范围内。

## 3. 正确性（位标记数组 ≡ 旧 HashSet）

- 读集合：旧实现 = 所有可达块语句/终结符里出现的「读局部 id」集合；新实现 = 同一次遍历在 `read[id]` 置 1；`mark` 幂等；`marked` 判同一集合成员；越界 id 忽略（正常 MIR 不存在）。`mark_place_write` 对裸局部不标（写不算读）、带投影写标基址与下标——与旧逐行一致。
- 可达块：旧 `seen.insert(b)` 首次访问为真；新 `seen[bi]=1` 首次访问；出边遍历（Goto/SwitchInt targets+otherwise）相同。
- 死赋值：`is_dead_assign` 仅把成员判据从 `HashSet::contains` 换成 `marked`；其后 `is_pure`、投影/裸局部判据不变；`dce_fn` 的删除条件（`any` 预筛 + 逐条删 + spans 同步）不变。
- 测试：新 `dce_read_flags_remove_dead_pure_assigns_only`（bb0：`_1 = _0`（未读 → 删）、`_2 = _0`（被 return 读 → 留）、`_3.x = _0`（带投影写 → 留）；断言 `removed_assigns=1`、`removed_blocks=0`、`changed=[0]`、语句 10→9、`_1` 赋值已删、`_2`/`_3.x` 保留）；既有 `dce_track_and_verify_after_dce_partial_recheck` 等全过；回归 71 行/1094 passed/0 failed/1 ignored（含 DCE 相关 checks/lower/borrow 等全部 lanc 测试）。

## 4. 性能证据（readall；单机 Windows debug；`--check`）

| 场景 | B3 起点 | B3-R10 | B3-R14 | **B3-R15** | 相对 B3 起点 |
|---|---|---|---|---|---|
| readall 4k | 0.62s | 0.34s | 0.32s | **0.28–0.30s** | ≈2.1× |
| readall 40k | 18.95s | 2.93–2.94s | 2.34–2.39s | **2.08–2.23s**（中位 ≈2.13） | **≈9.0×** |
| dce 段（40k） | — | — | 0.322s | **0.059s** | ≈5.5× |
| moves 段（40k） | — | — | 0.403s | 0.416s（未动） | — |

- readall 40k 实测 7 次：2.10 / 2.08 / 2.14（首轮干净批）+ 2.14 / 2.13 / 2.10 / 2.23（次轮；无并发）；中位 ≈2.13s；`--check` exit 0；readall 4k：0.28 / 0.29 / 0.30。
- readall 40k 累计阶段（`MAN_PHASE_TIME=1`，B3-R15）：parse 0.192、check 0.279、lower 0.715（**段 0.436**）、verify1 0.915（**段 0.200**）、borrow 0.996（0.081）、moves 1.412（**段 0.416**）、**dce 1.471（段 0.059；R14 0.322）**、verify2 1.474（0.003）。
- 归因：dce 段 0.322→0.059（−0.263s）；readall 总耗时 2.34–2.39→2.08–2.23（−0.24s，≈−10%）；其余段基本不变（lower/check/verify1/moves 仍在噪声内）。
- H3（B3-R15 后）：10k-fn **1.43s**/187.3MB（R14 1.67s；每函数小 DCE 也省掉 HashSet 分配）；10k-fields 0.23s/4.7MB；100k-lines 2.27s/253.4MB（R14 2.09s；单次波动，预算 10s/2048MB）；200-deep 0.23s exit1；many-blocks-4k 0.45s/50.5MB；H3 STRESS PASSED。
- 下一步候选（如实）：**moves 0.416**（`move_check` 两遍 transfer：不动点 + 报告重放；`Moved = HashSet<MoveKey>`/`place_key` 的 Vec 路径——需先插桩细分再动）、**lower 0.436**（1.6M 语句发射/临时槽）、**check 0.279**、**parse 0.192**；readall 仍非「快」（2.1–2.2s）；合成最坏例 320k 局部/40k 块；单机 Windows debug；未做 release/Linux/夜间 `-Hours 8`/多机/parser 等价/`entry_alloca` 全槽类。

## 5. 测试 / 门 / 提交（回填）
- 测试数：1734 → **1735**；`l-mir/tests/verify.rs` 25→26；诊断码 **102**；内建名 **32 行**；文法 69/95/17；bins 129。
- H3（B3-R15 后）：10k-fn 1.43s/187.3MB；10k-fields 0.23s/4.7MB；100k-lines 2.27s/253.4MB；200-deep 0.23s exit1；many-blocks-4k 0.45s/50.5MB；H3 STRESS PASSED。
- precheck（D91 P0 轮：1 次通过）——2026-12-22 06:13:37–06:19:18（≈341.4s；开跑 HEAD `30493d0e`（B3-R14 收口）+B3-R15；`CARGO_INCREMENTAL=0`）：musl 0、crates 0、lanc 定向 0（71 行/**1094** passed/0 failed/1 ignored：`l-mir/verify` **26**、`method_receiver` 2、`closure_owned_capture` 7、`const_strings` 18、`checks` 384/1 ignored、`dap` 107 等；未含 conformance 15）、clippy 0、fmt 0、evidence-counts 0。
- **官方门尝试 1 通过（稳定树；2026-12-22 06:19:19–06:30:09，≈650.7s；开跑 HEAD `30493d0e`（B3-R14 收口；树含 B3-R15 未提交改动；D91 门中 → 窗内无提交 `30493d0e..HEAD` 空）**：**exit 0 / 1735 passed / 0 failed / 6 ignored / 146 行 / 650.7s / `QUALITY GATE PASSED` / 门后孤儿 0**；fmt 0、clippy 0、Linux musl 过；QEMU boot smoke + H1 fuzz；`l-mir/verify` **26**、`method_receiver` 2、`closure_owned_capture` 7、`const_strings` 18、`checks` 384/1 ignored、`box_heap` 7、`box_field_move` 6、`borrow_soundness` 44、`replace_swap` 4、`for_borrow` 4、`move_borrow` 2、`array_elem_flags` 14、`array_init` 2、`init_flow` 10、`tuple_syntax` 6、`tuple_struct` 2、`real_bench` 5、`conformance` 15（完整）、`grammar_contract` 5、`nll` 2、`cli` 64、`dap` 107 等；`evidence counts` 门内 `EVIDENCE COUNTS OK`。**P-51**：窗内无提交（`30493d0e..HEAD` 空）→ 无需 P-51 重跑（门即稳定树）；**最终 1735 = 门 1735 + 0**（R14 1734 + `l-mir/verify` +1）。**D91 实测**：precheck 1 次通过 + 门 1 次；无失败/flake；门 650.7s（~10.8min）。
- **P-51**：窗内无提交（`30493d0e..HEAD` 空）→ 无需 P-51 重跑（门即稳定树）；见上。
- 最终：**1735 = 门 1735 + 0**；**提交**：**`b4b6d52f`**（`crates/l-mir/src/dce.rs` 位标记数组、`crates/l-mir/tests/verify.rs` 25→26、`evidence-counts.json`（tests 1739）、B3-R15 证据、P-124、21 §357、22 GAP-25、17 编译器正确性行、三环 GL-09 GAP-25 行、B3 台账 + 状态提交）；**门后孤儿 0**；**下一轮 B3-R16 自动开始**。

## 6. 边界（如实）与后续
- **本轮范围**：`crates/l-mir/src/dce.rs` 的 `reachable_blocks`/`read_locals`/`mark_*`/`is_dead_assign` 从 `HashSet<u32>` 改 `Vec<u8>` 位标记（+ `Flags`/`mark`/`marked`）；新 verify 测试 1 个。
- **未做/边界**：`is_pure`/DCE 判据未动（保守规则不变）；DCE 仍按函数全量两阶段（不可达 + 死赋值不动点）；`moves`/`lower`/`check`/`parse` 未动；`HashSet` 仍用于 `Moved`/`flag_roots`/`field_flags`（moves 段）；readall 仍合成最坏例；版本/平台边界同上（单机 Windows debug；未 release/Linux/夜间 soak/多机/parser 等价/`entry_alloca` 全槽类；未做形式化）。
- 仍缺（D90 全部 1.0 必做）：GAP-25 余项（readall 继续：moves/lower/check/parse、临时槽生命周期、liveness transfer 稀疏/持久；夜间 `stress-h3-soak.ps1 -Hours 8` 实跑归档、Linux 宿主原生全量、多机/RSS、parser 形式等价、`entry_alloca` 全槽类、H2 长期）；GAP-03 余项（FnOnce、方法 auto-mutation 余项、`*r` 引用 T/更广自别名、自定义迭代器、`&mut` match/`if let` 绑定、线程/锁/SMP/litmus、泛型 move/`Vec` 元素级 move、Drop trait、条件分支流敏感、`Shared` 引用 T）；GAP-07 余项（映射/权限/页表校验、`cap_revoke_all(domain)`、`validate`/EFAULT、故障处理、TOCTOU、页表隔离/CR3、CoW/在途 DMA、MMIO 解映射、跨包域检查、syscall 边界自动转换等；注：`user_slice_addr`/重叠检测/32 位上限已由新批 R13/R37/R38 实现，22 行「仍缺」文本陈旧待清理）；GL-11c 余项（HashMap 其他键值/`Entry`/`for`/`try_with_capacity`、`Box<HashMap>` for/Entry、`vec_try_with_capacity`、std/async/TLS/threads、allocator/Region/PlatformSpec）；GAP-28 余项（位域/寄存器布局 OQ-U-05、const 泛型 OQ-U-06、`const fn` 长度位置、枚举内指针/函数指针载荷、闭包/条件函数指针初值、`const fn` 内 const 指针/函数指针调用、`const` 聚合里的指针）；GL-04f/GAP-19 余项（`if let`/`while let`/`let ... else` 等）；GL-11a/b/d/f–k、GL-08/09/10、手册/dogfood/契约、COMMON-01。
- **GAP-25 仍 🟡**（B3-R1/R5/R6/R9/R10/R11/R14/R15 八刀：readall 40k 18.95→2.08–2.23s ≈9.0×；夜间 soak/Linux 宿主/多机/parser 等价/临时槽生命周期/verify1 继续仍在）；GAP-03、GL-11c/GAP-30、GAP-07、GAP-28、GAP-19/GL-04f 仍 🟡；Gate-L 未过、无发布；诊断码 **102**；测试 **1735**；bins **129**；文法 69/95/17。
- **落点/经验**：① **百万级「读标记」别用 `HashSet<u32>`**：SipHash 插入/查询 ≈30–50ns × 700 万次 = ≈250ms；按 id 下标的 `Vec<u8>` 位标记 + 内联 `mark/marked` 是 ~1ns 数组写；DCE 0.322→0.059s（5.5×）；② 先看 MIR 形状再动手：readall 每 `sum += v_i` 一个块（溢出检查 5–6 个临时槽 + 7 条算术 + switch），40k 块 → 100 万 Assign / 320 万语句；DCE 的 `read_locals` 每条约 5–8 次标记 → 700 万次；③ 位标记数组的越界 id 要**忽略**（`get_mut`），旧 HashSet 会记入——正常 MIR 全在范围内（verify 先跑）；④ 新增测试钉住 DCE 判据（死纯赋值删 / 被读留 / 带投影写留）与 `dce_track` 统计（`removed_assigns=1`、`changed=[0]`）；⑤ 测性能时别与回归/门/其他任务并发（本轮曾因后台回归导致 moves 段 0.41→0.88 的假波动，重测才准）；⑥ 后续大头：moves 0.416（两遍 transfer + `Moved` HashSet/`place_key` Vec——先插桩细分）、lower 0.436、check 0.279、parse 0.192。

## 7. 备注
- 同轮只动 `crates/l-mir/src/dce.rs`（读/可达标记数组）与 `crates/l-mir/tests/verify.rs`（+1 测试）；lowering/borrow/verify/codegen/诊断码/内建名零改动；未改 R14 的 liveness 快速路径/chunk 256、R10/R11/R9 的 worklist/CSR/覆盖表。
