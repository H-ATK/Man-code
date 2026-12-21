# GAP-25 P0：**按需算跨函数事实 / 按需跑 `CriticalSection` 效果**（无 ISR 且无 CS 局部 → 7 项事实与 CS 效果整段跳过；CS 效果再按函数早退）+ liveness `transfer` scratch / `live_apply` 小 ops 就地路径——readall 40k `--check` 2.93–2.94s → **2.52–2.60s**（≈1.14×；B3 起点 18.95s → **≈7.4×**）、verify1 1.33→**1.146s**、verify2 0.20→**≈0.003s**、readall 4k 0.34→**0.31s**；`checks` 383→384（新 CS 跳过条件回归）；测试 1728→1729；H3 仍过

> 台账：**B3** `docs/l9.5/mainline-40-rounds-2026-12-21-b3.md` R11；起点 HEAD `022633c6`（B3-R10 收口）。
> 性质：**GAP-25（P0 编译器正确性/性能）**——B3-R10 后 readall 40k 2.93–2.94s（verify1 1.33s；verify2 0.20s；lower 0.70、moves 0.41、dce 0.33）。R10 的临时插桩显示 verify1 里 **facts 92ms + `critical_section_effects` 115ms**；而 verify2（0.20s）几乎全是这两项——但 readall 既没有 `#[interrupt]` 函数、也没有任何 `CriticalSection` 类型的局部/参数：ISR 检查只对 ISR 函数报；CS 效果只在 `held` 非空时报、`held` 只能从 owned CS 参数 / `is_token` 局部进入 → **这两项对 readall 不可能产生任何诊断，却每次 verify（verify1+verify2）都白算**。另外 `critical_section_effects` 对每个函数都跑两轮块遍历（无 CS 局部的函数也跑）；liveness 的 `transfer_shared` 每块分配 `ops: Vec` + `live_apply` 每 transfer 建 `chunk_lists` 外层/内层 Vec。本轮：按需事实 + 按需 CS 效果 + CS 函数早退 + liveness 去分配。**语义不变**（规则/文案/诊断码零改动）。**编译器轮 → D91 全量门 + 完整 conformance**。
> 诊断码仍 **102**（零新码）；内建名仍 **32 行**；**测试 1728 → 1729（+1：`checks` 383→384；`l-mir/tests/verify.rs` 仍 24）**；bins 仍 128；文法仍 69/95/17。

## 1. 背景（B3-R10 后：verify1/verify2 里的「不可能报诊断」的白算）

- B3-R10：readall 40k 2.93–2.94s；阶段：parse 0.16、check 0.25、lower 0.70、**verify1 1.33**、borrow 0.08、moves 0.41、dce 0.33、**verify2 0.20**、readall 4k 0.34；H3 many-blocks-4k 0.47s。
- R10 插桩：verify1 = facts 92ms + cs 115ms + 其余（liveness/循环/预检）；verify2 0.20s ≈ facts+cs（verify2 只重验改动的 on_panic，一瞬）。
- 白算点：
  1. **7 项调用图事实**（`alloc_usage`/`isr_static_usage`×2/`blocking_usage`/`critical_section_usage`/`indirect_usage`/`unknown_external_usage`）每次 `verify_after_dce` 无条件全算（各扫全模块一遍）。其消费方：`check_isr_context`（只对 `is_interrupt` 函数报）、`critical_section_effects`（只在 `held` 非空时报）。**无 ISR 函数且无 CS 局部/参数 → 全部不可能产生诊断**。
  2. `critical_section_effects` 对每个非声明函数都跑 worklist（两轮块遍历 + `BTreeSet` 状态）；但 `held` 只从 owned CS 参数（`init`）/`is_token` 局部（`held.insert`）进入 → **函数里没有任何含 `CriticalSection` 的类型局部/参数 → `held` 恒空 → 无报告**。
  3. liveness：`transfer_shared` 每块（readall 40k）分配 `ops: Vec`；`live_apply` 每 transfer 建 `chunk_lists` 外层 Vec + 每 chunk 内层 Vec（小块 2–3 次小分配）。
- 注意：`alloc_usage` 还被 `main` 的 `no_alloc_violations`/`no_alloc_indirect_violations` 单独调用（不在 `verify_after_dce` 内），本次按需跳过不影响它们（它们各自算/各自查）。

## 2. 实现（B3-R11；`crates/l-mir/src/verify.rs` + `crates/lanc/tests/checks.rs`；lowering/MIR 形状/诊断码/文案零改动）

### 2.1 `verify_after_dce`：按需事实 / 按需 CS 效果
```
let need_isr = mir.fns.iter().any(|f| f.is_interrupt.is_some());
let need_cs  = mir.fns.iter().any(|f| f.locals.iter().any(|l| types.contains_critical_section(l.ty)));
let alloc_uses = if need_cs || need_isr { alloc_usage(mir, types) } else { Vec::new() };
let blocking   = if need_cs || need_isr { blocking_usage(mir) } else { Vec::new() };
let indirect   = if need_cs || need_isr { indirect_usage(mir, types) } else { Vec::new() };
let (unsafe_statics, any_statics, cs_uses, unknown_external) = if need_isr { (…4 项…) } else { (Vec::new(), …) };
if need_cs { critical_section_effects(mir, types, &alloc_uses, &blocking, &indirect, &mut diags); }
for (i, f) in … {
    if changed.is_none_or(|c| c.contains(&i)) { verify_fn(f, types, &mut diags); }
    if need_isr { check_isr_context(f, types, IsrFacts { alloc_uses: alloc_uses.get(i).copied().unwrap_or(false), unsafe_static: unsafe_statics.get(i).and_then(|x| x.as_deref()), …, }, &mut diags); }
}
```
- `need_cs` 用 `types.contains_critical_section(l.ty)`（**含 `&CriticalSection` 引用与聚合**）→ 保守：有 `&CS` 参数/局部也算（多算不漏算）；`is_token` 只看 owned，但 `need_cs` 允许引用，保证「&CS-only helper + 持有令牌的调用方」仍会跑 CS 效果并在调用点报（见 §3/测试）。
- `need_isr=false` → 连每函数 `check_isr_context` 调用都省（该函数对非 ISR 本来就是立刻 return）。

### 2.2 `critical_section_effects`：按函数早退
```
for f in &mir.fns {
    if f.is_decl || f.blocks.is_empty() { continue; }
    if !f.locals.iter().any(|l| types.contains_critical_section(l.ty)) { continue; }  // held 恒空
    …
}
```
- 只有含 `CriticalSection` 类型局部/参数（含引用，保守）的函数才跑 worklist + 重放；其余整函数跳过。

### 2.3 liveness：`transfer_shared` scratch + `live_apply` 小 ops 就地路径
- `transfer_shared(f, bi, base, scratch: &mut Vec<(u32,bool)>)`：liveness 持有一份 `ops_scratch` 跨块复用（`scratch.clear()`；≤128 语句线性去重；>128 语句 HashMap 去重后 `scratch.extend(m)`）。readall 40k 块省 4 万次 `Vec` 分配。
- `live_apply(base, ops)`：`ops.len() <= 32` 快速路径——`done: [bool; 32]`（栈上），按 chunk 就地合并（先处理该 chunk 的首个未 done op，再线性扫后续同 chunk op 一并应用到 `next`；越界 chunk 的 op 直接标 done 跳过）；**不建 `chunk_lists` 外层 Vec 也不给每 chunk 建内层 Vec**。>32 个净操作走原分组路径（≤256 线性分组 / >256 HashMap）。
- 未改：分块持久位集布局（4096 位/chunk、79 chunk）、单遍 worklist/CSR/lazy global（R10）、验证循环（R9）、`live_has/live_compare/live_union/live_apply` 语义。

## 3. 正确性/健全性（为什么跳过不丢诊断）

- **ISR**：`check_isr_context` 首行 `if f.is_interrupt.is_none() { return; }` → 只对 ISR 函数报；`need_isr=false` 时程序无 ISR 函数 → 无 ISR 诊断。ISR 事实只被 `check_isr_context` 与 CS 效果用。
- **CS 效果**：`cs_transfer_impl` 的报告块是 `if let Some(diags) = … { if !held.is_empty() { … } }`；`held` 初始 = CS-typed owned 参数（`init`）；`held.insert(root)` 只在 `is_token(root)`（owned CS 局部）时发生；`entry` 只在函数内由前驱传播 → **函数没有含 `CriticalSection` 类型的局部/参数 → `held` 恒空 → 无报告**。`need_cs` 用 `contains_critical_section`（引用/聚合都算）→ 只要可能有 owned 令牌的局部，一定有含 CS 类型的局部 → `need_cs=true`；`&CS`-only 函数也被 `need_cs`/早退判据计入（保守）。
- **liveness**：`scratch` 每次 `clear()` 后重填（无残留）；`live_apply` 的 ops 已按 local 去重（每个 local 只一项、末次值）；小路径与分组路径对同一 chunk 应用**同一组** ops，置/清位结果相同（组内顺序不影响：每个 local 唯一）；`next != *cur` 才分配新 chunk、`changed` 一致；`done` 数组下标 i/j < ops.len() ≤ 32。
- 测试：既有 CS 效果测试（`critical_section` 5 项：正例 CS 外分配/显式 drop 后分配；负例 format/drop(String)/vec_push/blocking/经 helper blocking/间接调用/print/extern）与 ISR 测试（10 项：间接调用、返回类型、引用签名、分配、static atomic、非原子 static mut、ISR-9 理由、blocking、CS 等）全过；新增跳过条件回归测试（见 §4）。

## 4. 测试（`checks` 383→384；测试 1728→1729；bins 128）

- 新 **`checks.rs::cs_effect_detection_survives_need_based_skip`**：① **&CS-only helper 的分配 + 持有令牌的调用方**：`fn helper(cs: &CriticalSection) { let s = format("n=@{1}") }`、`fn f() { let cs = critical_section_enter(); helper(&cs) }` → `--check` 失败且 `E-CS-EFFECT`、诊断含 `helper`（调用点报「调到会分配/释放内存的函数 `helper`」；`need_cs` 由含 CS 类型局部/参数判定、含引用 → helper/f 都跑）；② **纯非 CS 函数** `format` + `vec_push` → 通过（`need_cs=false` 路径：事实与 CS 效果整段不算，也不误报）。
- 既有 `critical_section_forbids_alloc_blocking_and_unknown_calls`（正例 + 8 类负例）等 CS 测试 5/5、ISR 测试 10/10 通过；`l-mir/tests/verify.rs` 24/24 通过。
- 回归：crates 6 个（l-mir 24）全过；`borrow_soundness` 44、`replace_swap` 4、`const_strings` 17、`for_borrow` 4、`move_borrow` 2、`array_elem_flags` 14、`array_init` 2、**`checks` 384/1 ignored**、`box_heap` 7、`box_field_move` 6、`init_flow` 10、`field_moves` 3、`nll` 2、`enum_drop` 3、`partial_init` 2、`tuple_syntax` 6、`tuple_struct` 2、`real_bench` 5、`closure_owned_capture` 6、`ref_container_borrow` 2、`hashmap` 5、`target32_*`、`cli` 64、`fmt` 7、`test_cmd` 26、`dap` 107 等（70 行/1088 passed/0 failed/1 ignored → 见 §5 回填）。
- `evidence-counts -Update`：bins 128、tests **1733**、ignored 6、cargo-passed **1727**、门预期 **1729** = manifest ✓；B2 台账 `checks` 声明迁移为 `384/1 ignored（B2-R30 当时 383）`（`-CheckOnly` OK）。

## 5. 性能证据（readall 40k；单机 Windows debug；`--check`）

| 场景 | B3 起点 | B3-R6 | B3-R9 | B3-R10 | **B3-R11** | 相对 B3 起点 |
|---|---|---|---|---|---|---|
| readall 4k | 0.62s | 0.42s | 0.36s | 0.34s | **0.31s** | ≈2.0× |
| readall 40k | 18.95s | 3.93–4.05s | 3.32–3.52s | 2.93–2.94s | **2.52–2.60s** | **≈7.4×** |
| verify1（40k） | — | 2.42s | 1.73s | 1.33s | **1.146s** | — |
| verify2（40k） | — | 0.195s | 0.20s | 0.20s | **≈0.003s** | — |

- readall 40k 实测三次：2.53s / 2.52s / 2.60s（`--check` exit 0）；readall 4k：0.31s / 0.31s / 0.32s。
- readall 40k 阶段（`MAN_PHASE_TIME=1`，B3-R11）：parse 0.16s、check 0.25s、lower 0.70s、**verify1 1.146s**、borrow 0.08s、moves 0.43s、dce 0.38s、**verify2 ≈0.003s**（facts+cs 全跳过，只重验 on_panic）。
- 收益归因（如实）：verify1 1.33→1.146（-0.184s）：facts+cs 跳过 ≈0.18–0.21s（readall 无 ISR/CS）；verify2 0.20→0.003（≈-0.20s）；liveness 的 scratch/small-path 收益未单独量化（混在 verify1 里；本轮未再插桩）。readall 40k 总耗时 -0.41s ≈ -14%。
- H3（B3-R11 后；`scripts\stress-h3.ps1 -Scale 1.0`）：10k-fn **1.75s**/175.7MB（R10 1.89s）；10k-fields 0.24s/4.7MB；100k-lines 2.19s/271.3MB（预算 10s/2048MB）；200-deep 0.24s exit1；many-blocks-4k 0.47s/50.9MB；H3 STRESS PASSED（硬预算）。
- 复现：生成器 = `fn main() i64 { let v0..v{N-1}: i64 = i; let mut sum = 0; sum = sum + v0; ...; return sum - 0i64 }`（N=4000/40000）；`lanc --check readall.man`；阶段 `MAN_PHASE_TIME=1 lanc --check readall.man`。
- 剩余瓶颈（如实）：verify1 1.146s ≈ liveness（R10 插桩为 727ms，R11 后未复测）+ 验证循环 76ms + 预检；lower 0.70s、moves 0.43s、dce 0.38s；verify2 已≈0（仅改动函数）。下一步候选：liveness transfer 的 79 Rc 克隆/chunk 拷贝（换 chunk 规模或布局）、lowering 临时槽生命周期、moves/dce、readall 之外夜间 soak/Linux 宿主/多机/parser 等价/`entry_alloca` 全槽类。**本轮不声称 readall「已解决」**——2.5–2.6s 仍偏慢（合成最坏例：320k 局部/40k 块）。

## 6. 测试 / 门 / 提交（回填）
- 测试数：1728 → **1729**；`checks` 383→384（+1）；`l-mir/tests/verify.rs` 24；诊断码 **102**；内建名 **32 行**；文法 69/95/17；bins 128。
- H3（B3-R11 后）：（回填）
- precheck（D91 编译器轮：1 次通过）——2026-12-22 03:50:17–03:56:04（≈347.0s；开跑 HEAD `022633c6`（B3-R10 收口）+B3-R11；`CARGO_INCREMENTAL=0`）：musl 0、crates 0、lanc 定向 0（70 行/**1088** passed/0 failed/1 ignored：`checks` **384/1 ignored**、l-mir/verify 24、closure_owned_capture 6、box_heap 7、box_field_move 6、borrow_soundness 44、replace_swap 4、const_strings 17、for_borrow 4、move_borrow 2、array_elem_flags 14、array_init 2、init_flow 10、tuple_syntax 6、dap 107 等；未含 conformance 15）、clippy 0、fmt 0、evidence-counts 0（含 B2 台账 `checks` 声明迁 384/1 ignored（当时 383））。
- **官方门尝试 1 通过（稳定树；2026-12-22 03:56:04–04:07:17，≈672.8s；开跑 HEAD `022633c6`（B3-R10 收口；树含 B3-R11 未提交改动；D91 门中修复 AI 只读/待命 → 窗内无提交 `022633c6..HEAD` 空）**：**exit 0 / 1729 passed / 0 failed / 6 ignored / 145 行 / 672.8s / `QUALITY GATE PASSED` / 门后孤儿 0**；fmt 0、clippy 0、Linux musl 过；QEMU boot smoke + H1 fuzz；`checks` **384/1 ignored**、`l-mir/verify` 24、`closure_owned_capture` 6、`box_heap` 7、`box_field_move` 6、`borrow_soundness` 44、`replace_swap` 4、`const_strings` 17、`for_borrow` 4、`move_borrow` 2、`array_elem_flags` 14、`array_init` 2、`init_flow` 10、`tuple_syntax` 6、`tuple_struct` 2、`real_bench` 5、`conformance` 15（完整）、`grammar_contract` 5、`nll` 2、`cli` 64、`dap` 107 等；`evidence counts` 门内 `EVIDENCE COUNTS OK`。**P-51**：窗内无提交（`022633c6..HEAD` 空）→ 无需 P-51 重跑（门即稳定树）；**最终 1729 = 门 1729 + 0**（R10 1728 + `checks` +1）。**D91 实测**：precheck 1 次通过 + 门 1 次；无失败/flake；门 672.8s（~11.2min）。
- **P-51**：窗内无提交（`022633c6..HEAD` 空）→ 无需 P-51 重跑（门即稳定树）；见上。
- 最终：**1729 = 门 1729 + 0**；**提交**：**`8ed99d76`**（`crates/l-mir/src/verify.rs` + `crates/lanc/tests/checks.rs` 383→384 + `evidence-counts.json`、B2 台账 `checks` 声明迁 384、B3-R11 证据、P-120、21 §353、22 GAP-25、17 编译器正确性行、三环 GL-09 GAP-25 行、B3 台账 + 状态提交）；**门后孤儿 0**；**下一轮 B3-R12 自动开始**。

## 7. 边界（如实）与后续
- **语义**：ISR/CS 规则、诊断码、文案、触发条件零改动；跳过只发生在「没有 ISR 函数且没有含 CS 类型局部/参数」/「函数无含 CS 类型局部/参数」的函数上——§3 证明这些情形下 `check_isr_context`/CS 报告不可能产生诊断；`&CS`-only 函数被 `contains` 计入（保守）；`no_alloc_violations` 等另算 `alloc_usage`，不受影响。liveness scratch/小路径与旧路径结果相同（§3）。
- **性能边界**：readall 40k 2.52–2.60s 仍偏慢；verify1 1.146s 中 liveness 最大（R10 插桩 727ms，未复测）；lower 0.70、moves 0.43、dce 0.38；verify2 ≈0；readall 为合成最坏例；单机 Windows debug；未做 release/Linux 宿主/多机/夜间 `-Hours 8`/parser 形式等价/`entry_alloca` 全槽类；未改 lowering 临时槽；未做形式化。
- 仍缺（D90 全部 1.0 必做）：**GAP-25 余项**：夜间 `stress-h3-soak.ps1 -Hours 8` 实跑归档、Linux 宿主原生全量、多机/RSS 负载、parser 形式等价、`entry_alloca` 全槽类循环覆盖、readall 继续（liveness Rc/chunk、临时槽生命周期、moves/dce）、H2 差分长期；**GAP-03 余项**：FnOnce、方法调用自动判写、`*r` 引用 T/更广自别名、自定义迭代器、`&mut` match/`if let` 绑定、OQ-U-07/08/09/线程锁 SMP；**GAP-07 余项**：映射/权限/页表校验（范围内未映射仍 UB）、`cap_revoke_all(domain)`（无任务/域模型）、`validate`/EFAULT 协议、故障处理、TOCTOU、页表隔离/CR3/独立地址空间、CoW/在途 DMA、MMIO 解映射、跨包域检查/链接分节、syscall 边界自动转换、checked 字节级/批量/多架构变体、`user_slice_addr`、32 位目标、重叠检测；GL-11c 余项（HashMap 其他键值/`Entry`/`for`、`Box<HashMap>` for/Entry、`try_with_capacity`、std/async/TLS/threads、allocator/Region/PlatformSpec）；GAP-28 余项（位域/寄存器布局 OQ-U-05、const 泛型 OQ-U-06、`const fn` 长度位置、枚举内指针、const 指针/函数指针聚合、两层以上别名）；GL-04f/GAP-19 余项；GL-11a/b/d/f–k、GL-08/09/10、手册/dogfood/契约、COMMON-01。
- **GAP-25 仍 🟡**（B3-R1/R5/R6/R9/R10/R11 六刀：readall 40k 18.95→2.52–2.60s ≈7.4×；夜间 soak/Linux 宿主/多机/parser 等价/临时槽生命周期/verify1 继续仍在）；GAP-03、GL-11c/GAP-30、GAP-07、GAP-28、GAP-19/GL-04f 仍 🟡；Gate-L 未过、无发布；诊断码 **102**；测试 **1729**；文法 69/95/17；bins 128。
- **落点/经验**：① 编译器里「对所有函数都跑的分析」要问**它的报告条件**：`check_isr_context` 只对 `is_interrupt` 报；CS 效果只在 `held` 非空报、`held` 只能由 CS 类型局部/参数进入——于是「无 ISR 且无 CS 局部」的程序（大量普通程序）可以整段跳过 7 项事实+CS 效果（readall verify1 -0.18s、verify2 -0.20s）；② `need_cs` 用 `contains_critical_section`（**含 `&CS` 引用/聚合**）而非「owned CS 局部」——保持保守：`&CS`-only helper 仍计入，配合「持有令牌的调用方在调用点报」；测试 `cs_effect_detection_survives_need_based_skip` 钉住「不能因为跳过而漏报」与「纯非 CS 函数不误报」；③ 同类分析内部再**按函数早退**（无 CS 类型局部 → `held` 恒空 → 跳过 worklist/重放）；④ liveness 热路径的逐块小分配：`transfer` 的 ops 列表用调用方 `scratch` 复用；`live_apply` 对 ≤32 个净操作走栈上 `done[32]` 就地按 chunk 合并（不建 `chunk_lists`/内层 Vec）；⑤ 加 `checks` 测试后要同步 `evidence-counts` 的**历史声明**：B2 台账里 `checks` 计数旧值须标注「（B2-R30 当时 383）」并把新值写成当前值（`-CheckOnly` 会报 2 处不符）；⑥ 剖析时要分清「phase 标记的区间」与「函数内计时」：R10 的 `[vprof]` 合计与 phase `verify1` 差值提示 phase 区间还含别的步骤，别把 phase 数字当 verify_after_dce 精确值。

## 8. 备注
- 同轮只动 `crates/l-mir/src/verify.rs` + `crates/lanc/tests/checks.rs`（+1 测试）；lowering/borrow/DCE/codegen/诊断码/内建名零改动；未改 R10 的单遍 worklist/CSR/lazy global 与 R9 的代数覆盖表；未改 `alloc_usage` 等事实函数本身。
