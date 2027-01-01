# Archive — 09-MIR、CFG与验证器.md

> 来源：`设计文档/09-MIR、CFG与验证器.md`（D508 token 瘦身；原文未改，仅移出正文）
> 备份：`Man大文件/token-slim-2027-01-01/Man语言开发/09-MIR、CFG与验证器.md`
> 说明：以下为移出的非规范/历史/证据/实现状态内容；正文保留指针。当前口径见 19 D505/D507/D508。

---

## 归档段：原 §6–§10（实现落点/测试与验收/现状与差距/开放问题/交叉引用） 归档

## 6. 实现落点

### 6.1 文件与关键类型（`crates/l-mir/`）

| 文件 | 行数 | 关键类型/函数 | 状态 |
|---|---|---|---|
| `src/mir.rs` | 334 | `Mir` `MirFn` `BasicBlock` `Local` `MirGlobal` `GlobalInit` `Place` `Projection` `Rvalue` `Operand` `ConstValue` `Callee` `AsmReg` `Statement` `Terminator` `BinOp` `UnOp` `BlockId`；`Place::last_ty` | ✅ |
| `src/lower.rs` | 1800 | `lower` / `lower_with` / `LowerResult`；`FnBuilder`（字段见下）；`lower_body` `lower_stmt` `lower_expr` `lower_match` `lower_if` `lower_while` `lower_loop` `emit_return` `release_all_locals` `trap_block` `branch_on` `new_live_temp` `check_nonzero` `check_min_div` `check_shift_range` `check_float_to_int` `lower_checked_arith` `try_place` `lower_place` `lower_operand` `asm_arg` `finish` | ✅ |
| `src/print.rs` | 325 | `print_fn` `print_program` `ty_name`；内部 `print_stmt` `print_term` `print_place` `print_operand` `print_const` `print_rvalue` `bin_name` | ✅ |
| `src/verify.rs` | 703 | `verify` `verify_fn` `verify_ok`；辅助 `liveness` `place_ty` `rvalue_ty` `used_locals` `collect_operand` `find_ty` | ✅（CFG must-live 数据流，P0-24；残留限制见 §5.6） |
| `src/dce.rs` | 262 | `dce` `dce_fn` `DceStats` `reachable_blocks` `read_locals` `mark_place_read` `mark_place_write` `mark_index_locals` `is_dead_assign` `is_pure` `operand_is_pure` `place_is_pure` | ✅ |
| `src/lib.rs` | 28 | 重导出 `dce` `lower` `lower_with` `LowerResult` `verify` `print_*` `ty_name` 与全部 MIR 类型 | ✅ |
| `tests/lower.rs` | 188 | 17 条降级测试（源码 → MIR 文本） | ✅ |
| `tests/print.rs` | 211 | 5 条格式测试（手搭 MIR） | ✅ |
| `tests/verify.rs` | — | 13 条验证器测试（含 block-order 无关性、块内重复 Live、未 Live 就 Dead、Drop 负例） | ✅ |

**`FnBuilder` 的关键字段**（`lower.rs:105-156`）——理解降级必须看这几个：

| 字段 | 作用 |
|---|---|
| `locals` / `local_map` / `params` | HIR `LocalId` → MIR `LocalId` 映射；`u32::MAX` 是 `_` 占位，不能当下标（`lower.rs:315-325`） |
| `blocks: Vec<BlockDraft>` | 构造期终结符是 `Option`，`finish()` 时补 `Unreachable` |
| `current: Option<usize>` | `None` = 当前块已终结，后续 `emit` 被忽略（`lower.rs:241-248`） |
| `loops: Vec<(BlockId, BlockId)>` | `(continue, break)` 栈 |
| `ret_slot: Option<LocalId>` | 专用返回槽 |
| `live: Vec<bool>` | 与 `StorageLive/Dead` 同步的镜像，用来配平 |
| `trap: Option<BlockId>` | 函数级陷阱块（懒建、复用） |
| `tag_ty` / `bool_ty` | 预先登记的 `TyId`（`lower_with` 里 `types.u32()`/`types.bool()`），避免"按特征找类型"（`lower.rs:28-32`） |
| `global_names` | 全局下标 → 名字 |
| `debug` | 历史开关：`LowerOptions.debug` 仍由 `-O0/-O1` 传入，但**不再决定溢出检查**；溢出/移位检查由 `overflow_checks` 决定（默认 `true`，D70，`main.rs:1004`） |

### 6.2 验证器：规范算法（CFG must-live 数据流）——P0-24 已落地

**必须**在**每个块的入口**算出"从这条路径进来时，哪些局部已经 Live 且还没 Dead"。`StorageLive/Dead` 是**状态转移**，`Use` 是**检查**。下面的 worklist 伪代码是**规范目标**；当前实现（`verify.rs:288-350`）已用 `live_in[b] = ∩ live_out[pred]` 不动点 + 不可达块全局并集打底，但**重复 Live 只查块内**、不维护跨块 `dead_set`（与伪代码不完全等价，见 §5.6）。

```text
// 状态 = (live_set, dead_set)；dead 表示"曾经 Live 过且已 Dead"（用于 use-after-dead）
// 汇合时 live 取**交集**（must-live）：只在一个分支上 Live 的局部，在 join 处视为未 Live，
// 于是"join 之后读它"会被正确报错（这正是 C-4 要的那类负例）。

verify_fn(f):
    n = f.blocks.len()
    in_states: Map<BlockId, State>
    worklist: Queue<BlockId> = [bb0]
    in_states[bb0] = (params ∪ {ret_slot}, ∅)      // 入口：参数与返回槽已 Live
    reported: Set<(BlockId, LocalId, Kind)>         // 去重

    while let Some(b) = worklist.pop():
        (live, dead) = in_states[b]
        for stmt in f.blocks[b].stmts:
            match stmt:
                StorageLive(x):
                    if x ∈ live or x ∈ dead: report(E-MIR-DOUBLE-LIVE, x)
                    live.insert(x); dead.remove(x)
                StorageDead(x):
                    if x ∉ live: report(E-MIR-DEAD-NOT-LIVE, x)
                    live.remove(x); dead.insert(x)
                Assign{place, value}:
                    check_types(place, value)                     // 规则 3/4
                    for y in reads(value):
                        if y ∉ live: report(E-MIR-NOT-LIVE, y)     // 规则 5
                Asm{args, outputs}:
                    for (_, op) in args:    if op.local ∉ live: report(E-MIR-NOT-LIVE)
                    for (_, p)  in outputs: if p.local  ∉ live: report(E-MIR-NOT-LIVE)
                Panic: {}
        match terminator:
            Return{Some(op)}: if op.local ∉ live: report(E-MIR-NOT-LIVE)
            Goto{t}:                       propagate(t, (live, dead))
            SwitchInt{targets, otherwise}: propagate each
            Return{None} / Unreachable:    {}
    // 收尾：不可达块只做**形状检查**（类型/跳转目标），**不**做 live 检查
    for b in 0..n: if b ∉ in_states: verify_shapes_only(b)

propagate(t, state):
    if t ∉ in_states: in_states[t] = state; worklist.push(t)
    else if in_states[t] != state:
        merged = (in_states[t].live ∩ state.live,
                  in_states[t].dead ∪ state.dead
                  ∪ (in_states[t].live \ state.live)      // 本路径上它已 Dead
                  ∪ (state.live \ in_states[t].live))
        if merged != in_states[t]: in_states[t] = merged; worklist.push(t)
```

**关键性质（可验收；P-1 已有测试，其余仍需补）**：

| # | 性质 | 怎么测 | 现状 |
|---|---|---|---|
| P-1 | 不依赖块编号：块顺序改变后验证结果不变 | `liveness_verdict_does_not_depend_on_block_numbering`（已落地，覆盖"换块编号结论不变"） | ✅ |
| P-2 | 分支一边 live、另一支未 live 时，在 join 之后读 → **报 `E-MIR-NOT-LIVE`** | `read_after_join_where_only_one_branch_lives_is_rejected` | ⬜ 待补 |
| P-3 | 循环回边：第二次到达头块时状态收敛（不动点） | `loop_back_edge_reaches_a_fixed_point` | ⬜ 待补 |
| P-4 | 不可达块里未 Live 就读 → **不报** live 错（形状错照报） | `unreachable_block_is_not_liveness_checked` | ⬜ 待补 |
| P-5 | 参数与返回槽从一开始就 live | `parameters_and_return_slot_are_live_at_entry` | ⬜ 待补 |
| P-6 | 改成路径敏感后，`lower.rs` 的顺序依赖可以删掉，且**所有**降级测试仍绿 | 删掉技巧后跑 `tests/lower.rs` + `tests/verify.rs` 全绿 | ⬜ 未做（技巧仍保留） |

**迁移步骤（一次一层；P0-24 已完成第 1 步，其余未完成）**：
1. ✅ 先把 `verify.rs` 改成 CFG 数据流（**不加**新检查）——P0-24 已落地，`liveness_verdict_does_not_depend_on_block_numbering` 钉住"换块编号结论不变"；
2. 🟡 再补 C-4 要求的 5 类 CFG 负例（分支/回边/unreachable/match join/参数）——目前只补了"块内重复 Live / 未 Live 就 Dead"两类；
3. ⬜ 最后删掉 `lower.rs` 的两处顺序依赖（`emit_return` 的"新开块"、`lower_match` 的"join 最后分配"），跑全量；
4. ⬜ 收紧：`Return.value` 类型、`Call` 签名、`Asm` outputs 三处补检查（§5.6 缺口表）。

### 6.3 降级器的实现要点（照这个顺序读源码）

| 步骤 | 函数 | 关键点 |
|---|---|---|
| 入口 | `lower_with` | 先 `types.u32()`/`types.bool()` 登记；逐函数建 `FnBuilder`；全局初始化器只认 `Zero/Int/Bool` |
| 建块 | `new_block` / `switch_to` / `terminate` | `terminate` 对已终结块是 **no-op**（`lower.rs:277-284`），所以"在终结后的块里发语句"会静默丢弃——`emit` 也是 no-op（`241-248`）。**这是刻意的**：`break` 之后的语句属于死代码，由验证器/DCE 处理 |
| 切块（唯一入口） | `branch_on(cond, fail)` | 新块 + `SwitchInt{[(1,next)], otherwise:fail}` |
| 失败块 | `trap_block()` | 懒建、函数级复用 |
| 返回 | `emit_return` | 新 exit 块 + 配平 Dead + `Return` |
| 表达式 | `lower_expr` 返 `Option<Rvalue>` | **只算不发**；返回 `None` 表示"无法降级"，调用方必须报错，不许静默丢 |
| 值 → 操作数 | `lower_operand` | 字面量直通；place 直通 `Copy`；否则 `lower_expr` + 落临时 |
| 写目标 | `try_place` | **只认真 place**；`*expr` 特判；其余返 `None` → 调用方报 `E-NOT-A-PLACE` |
| 收尾 | `finish` | 填陷阱块、补 `Unreachable`、空函数返 `None` |

**性能注意（L7 已固化，别改回去）**：`lower_operand` 的字面量快路径（`1525-1546`）与"`bool` 条件直接进 `switch`"是两个实测有 10–70% 影响的形状（`emit.rs:1250-1276`、`lower.rs:1526-1531` 注释）。改降级形状前先看 `docs/l7/release-design.md` §2.6/§2.13d。

---

## 7. 测试与验收

### 7.1 已有测试（全部 ✅）

| 文件 | 测试 | 钉住什么 |
|---|---|---|
| `crates/l-mir/tests/lower.rs` | `straight_line_function` | 函数头/`add`/`return` |
| | `let_becomes_a_local_and_an_assign` | `let _0: i64;` + `const 7` |
| | `assignment_shows_in_mir` | 赋值可见（`const 2` 只出现一次） |
| | `struct_construction_becomes_aggregate` | `aggregate Point` |
| | `field_read_shows_offset_in_place` | `_0.b` |
| | `deref_shows_as_projection` | `.*` |
| | `cast_keeps_source_type` | `cast(copy _0 as u8)` |
| | `call_to_another_function` | `call fn#0()` |
| | `every_function_has_exactly_one_block_terminated_by_return` | 单块 + `return` |
| | `loop_lowers_to_a_back_edge` | 回边 |
| | `while_lowers_to_switch_and_branch` | `switch` + `0 ->` + `goto` |
| | `match_lowers_to_tag_switch` | `tag(_0)` + `switch` |
| | `match_without_wildcard_has_unreachable` | 穷尽 match → `unreachable` |
| | `break_jumps_out_of_the_loop` | `goto` + ≥2 块 |
| | `storage_dead_is_emitted_before_return` | `storage_live(_1)`/`storage_dead(_1)`，且 Dead 在 `return` 前 |
| | `parameters_are_not_released` | 参数不 Dead |
| | `lowering_produces_verified_mir` | 降级产物过验证器 |
| `crates/l-mir/tests/print.rs` | `prints_a_simple_function` | 格式契约（§4.4） |
| | `every_block_has_a_terminator` | M-1 |
| | `switch_int_renders_targets` | `switch ... otherwise -> bb3` |
| | `type_names_come_from_the_table` | `ty_name` 覆盖 u8/ptr/ref/array/struct/enum |
| | `struct_field_offset_is_visible_in_place` | `_0.b` |
| `crates/l-mir/tests/verify.rs` | `a_well_formed_function_passes` | 正例 |
| | `jump_to_missing_block_is_rejected` | `E-MIR-BLOCK` |
| | `switch_with_duplicate_values_is_rejected` | `E-MIR-DUP-TARGET` |
| | `switch_on_non_integer_is_rejected` | `E-MIR-SWITCH-NOT-INT` |
| | `assign_type_mismatch_is_rejected` | `E-MIR-MISMATCH` |
| | `use_before_storage_live_is_rejected` | `E-MIR-NOT-LIVE` |
| | `function_with_no_blocks_is_rejected` | `E-MIR-BLOCK` |
| | `liveness_verdict_does_not_depend_on_block_numbering` | P-1：换块编号结论不变（P0-24 回归） |
| | `double_live_in_one_block_is_still_rejected` | 规则 10：块内重复 Live |
| | `storage_dead_without_any_live_is_still_rejected` | 规则 11：未 Live 就 Dead |
| | `drop_of_copy_type_is_rejected` / `drop_before_storage_live_is_rejected` / `drop_of_owned_string_is_accepted` | 规则 12：Drop 的类型/live（GL-04a） |
| `crates/lanc/tests/checks.rs` | `mir_shows_the_division_check` | 除零检查在 MIR 里可见 |
| | `shift_range_check_appears_in_ir` | 移位检查穿到 IR |
| | `division_without_panic_handler_is_rejected` | `E-NO-PANIC-HANDLER`（跨到 11 章） |
| `crates/lanc/tests/checks.rs`（DCE 组） | `dead_pure_computation_is_removed` | 纯死计算删掉 |
| | `dead_computation_with_a_call_is_kept` | 调用保留 |
| | `dead_computation_reading_through_a_pointer_is_kept` | `*p` 读保留 |
| | `code_after_return_is_dropped` | `return` 之后的块清空 |

### 7.2 应当补的测试（⬜，按优先级）

| # | 测试名（建议） | 覆盖 | 优先级 |
|---|---|---|---|
| T-1 | `read_after_join_where_only_one_branch_lives_is_rejected` | C-1/C-4：分支一边先 use | P0 |
| T-2 | `loop_back_edge_reaches_a_fixed_point` | 循环回边 | P0 |
| T-3 | `unreachable_block_is_not_liveness_checked` | unreachable | P0 |
| T-4 | `verifier_is_independent_of_block_order` | 打乱块序结果不变（✅ 已落地，实测名 `liveness_verdict_does_not_depend_on_block_numbering`） | P0 |
| T-5 | `dead_local_without_live_is_rejected` | `E-MIR-DEAD-NOT-LIVE` 负例（✅ 已落地，实测名 `storage_dead_without_any_live_is_still_rejected`） | P1 |
| T-6 | `double_storage_live_is_rejected` | `E-MIR-DOUBLE-LIVE` 负例（✅ 已落地，实测名 `double_live_in_one_block_is_still_rejected`，块内口径） | P1 |
| T-7 | `param_index_out_of_range_is_rejected` | `E-MIR-LOCAL` 负例 | P1 |
| T-8 | `return_value_type_must_match_fn_ret` | `Return` 类型检查（现无） | P1 |
| T-9 | `asm_output_place_must_be_live` | `Asm` outputs live 检查（现无） | P1 |
| T-10 | `verifier_catches_lowering_bugs`（fuzz） | 随机坏 MIR 不 panic（原文档 §9-6） | P2 |
| T-11 | `mir_dce_preserves_panic_path` | DCE 后仍有 `panic` + 陷阱块可达 | P1 |
| T-12 | `emit_mir_is_stable_for_the_slice`（快照） | 整段文本快照，防格式漂移 | P2 |

### 7.3 验收门槛（本章"完成"的判据）

| 判据 | 现状 |
|---|---|
| `--emit-mir` 对切片 + struct/enum/loop/match 输出可读且被测试钉住 | ✅ |
| 每个验证器诊断码都有**至少一条负例** | 🟡 10 码中多数有负例（2026-12-14 `tests/verify.rs` 13 条）；`E-MIR-LOCAL` / `E-MIR-TYPE` 仍缺 |
| 验证器不依赖块编号（CFG 数据流） | 🟡 P0-24 已落地（`liveness_verdict_does_not_depend_on_block_numbering`）；残留"重复 Live 只查块内"的已知限制（§5.6） |
| 降级产物 100% 过验证器（含借用检查后、DCE 后各一遍） | ✅ `main.rs:706-725` |
| 所有"语义层接受、codegen 拒绝"的路径都改成显式诊断 | 🟡 有 3 处例外（§8 P0-5、P1-4、P1-6） |
| MIR 指令集与本章表格**一一对应**（无表外指令、无指令漏表） | 🟡 第 1 轮口径已过时：`mir.rs` 当前变体多于表内（原子/字符串/Vec/Cap/格式化等），本次大改**未**全量重生成 |

### 7.4 证据口径说明（⚠️）

`lower.rs` / `mir.rs` / `emit.rs` 的注释里引用了 `I-02`…`I-18` 这类"台账编号"（例：`lower.rs:446`「测试 I-16」、`mir.rs:39`「见测试 I-05」）。**该台账不在本仓库**（`docs/` 下无对应文件），所以本章一律用**可执行的测试名**作为证据，不用 `I-xx`。若台账存在，应补进 `docs/` 并在 18 章索引。

---

## 8. 现状与差距

### 8.1 ✅ 已实现（有测试证据）

| 项 | 证据 |
|---|---|
| MIR 数据结构（`Place`/`Rvalue`/`Operand`/`Statement`/`Terminator`/`Projection`，每层带 `TyId`） | `mir.rs`；`tests/print.rs::type_names_come_from_the_table` |
| `--emit-mir` 文本 | `print.rs`；`tests/print.rs` 5 条 + `tests/lower.rs` 17 条 |
| HIR → MIR 降级（直线/if/while/loop/break/continue/match/struct/enum/array/asm/global） | `lower.rs`；`tests/lower.rs` 17 条 |
| 失败块（除零/取余零/移位越界/`MIN÷-1`/溢出/`f as iN`） | `lower.rs`（`lower_checked_arith`/`check_*`）；`checks.rs` 的 QEMU 组 |
| 验证器 10 码 12 规则（CFG must-live 数据流，P0-24） | `verify.rs`；`tests/verify.rs` 13 条 |
| 数组越界检查（常量 `E-INDEX-OOB` + 运行期 `index < len` trap，P0-14） | `lower.rs:2588-2593,3060-3093`；`constant_index_out_of_bounds_is_rejected`、`runtime_index_out_of_bounds_panics` |
| 有符号减法溢出公式（P0-23 已修） | `lower.rs:3268-3279`；`subtraction_does_not_false_positive_overflow`、`subtraction_still_detects_real_overflow` |
| Drop / move 的 MIR 层（GL-04a 部分：`Statement::Drop` + `E-MIR-DROP` + move 检查） | `mir.rs:634-641`、`verify.rs:149-188`、`l-borrow/src/move_check.rs`；`crates/lanc/tests/drop_frontend.rs` |
| DCE（不可达块 + 纯死赋值，借用检查之后，删完再验） | `dce.rs`；`main.rs:719-725`；`checks.rs` DCE 组 4 条 |
| 全局 `static`/`static mut` + `#[used]` + `#[repr(align)]` | `mir.rs:24-43`；`lower.rs:60-94`；`static_mut_emits_a_global`、`repr_align_actually_aligns_the_global` |
| LLVM 映射（每条指令都有对应；`bool` 条件用 `br i1`） | `emit.rs`；`l-codegen-llvm/tests/emit.rs` 10 条 |

### 8.2 🟡 / ⬜ 差距（按优先级）

| # | 缺口 | 影响 | 处置 |
|---|---|---|---|
| **P0-1** | **已修（P0-24）**：验证器已是 CFG must-live 数据流，不再依赖块编号；`lower.rs` 的"join 最后 / exit 编号最大"仍保留但已非正确性必需 | 曾是"重排块就误报"；现由 `liveness_verdict_does_not_depend_on_block_numbering` 钉住 | C-1；残留限制见 §5.6（重复 Live 只查块内） |
| **P0-2** | 部分已补（P0-24 同批）：`E-MIR-DOUBLE-LIVE`/`E-MIR-DEAD-NOT-LIVE` 已有负例、块序无关性有测试；`E-MIR-LOCAL`/`E-MIR-TYPE` 仍缺负例，C-4 的 5 类 CFG 场景仍缺 | 验证器回归保护不完整 | §7.2 T-1…T-3、T-7 |
| **P0-3** | `-MIN` **无溢出检查**（所有优化级别都回绕） | D70 的二元 `+ - *` 检查不覆盖一元 `-`，属**规范缺口** | 11 章 C-11-1 / OQ-11-2：`Unary{Neg}` 应降成 `0 - x` + 溢出检查，或明确写"一元负静默回绕" |
| **P0-6** | **已修（P0-23，批 ①）**：`Sub` 的第二项改为 `l ^ r`（`lower.rs:3268-3279`） | 曾使 `-O0` 下正常减法被 panic（`BLP`） | 回归 `subtraction_does_not_false_positive_overflow`、`subtraction_still_detects_real_overflow`；历史教训见 §5.8 L-11 |
| **P0-4** | **已修（P0-14，批 ④-2）**：常量下标 check 期 `E-INDEX-OOB`，非常量下标插 `index < len` → trap | 安全代码越界读错值/UB 的历史缺口 | 11 章 §4.1/§4.5 同步；回归 `constant_index_out_of_bounds_is_rejected`、`runtime_index_out_of_bounds_panics` |
| **P0-5** | `inout`/`lateout` 被静默丢弃（`resolve.rs:919-923`），但 parser 已按"它们是操作数"校验 `$N`（`parser.rs:1573-1600`） | "语义层接受、codegen 拒绝" = 硬规则 2 的 P0；实际会在 llvm-as 炸 | 改成显式 `E-UNSUPPORTED`（"v1 只支持 in/out"） |
| P1-1 | `BinOp::Checked*`/`Wrapping*` 无生产者；`Operand::Move` 无生产者 | 死枚举；`--emit-mir` 永远看不到 checked 变体 | 要么接语言 API（11 章），要么删枚举（评审） |
| P1-2 | `GlobalAddr`/`EnumTag`/`PtrOffset`/`FnAddr` 的 `rvalue_ty` 返回 `None` → 类型一致性**被跳过**（**已知算法限制**，不是已支持） | 降级器 bug 可溜过验证 | 给 `rvalue_ty` 补实现（§5.6） |
| P1-3 | `let` 无类型时 `unwrap_or(self.ret)` 兜底 | "猜类型"的残留 | 改成提前返回 + `E-MISSING-TYPE` |
| P1-4 | `Call` 实参降级失败塞 `Const(Unit)` 占位（`lower.rs:890-896`） | 掩盖错误 | 改成 `?` + 诊断 |
| P1-5 | `AsmReg::Fixed` 不校验寄存器名（`in("nosuchreg")` 一路到底） | 错在 llvm-as，不在 Man 诊断里 | 加寄存器名白名单 + 新码 `E-ASM-REG`（需 18 章登记） |
| P1-6 | `Repeat` 非零 `count > 1024` → 编译器 `panic!` | 编译器崩 = 最差体验 | 改 `E-UNSUPPORTED` |
| P1-7 | `Statement::Asm` 完全不参与验证（`verify.rs:73`） | outputs 可写未 live 局部 | 加检查（T-9） |
| P1-8 | Drop 只完成 GL-04a 一层（`Statement::Drop` + 隐式析构 + `drop(v)`）；Drop trait、pattern binding、泛型 move、`panic=abort` 未做（GAP-06） | 原文档 §4.2「显式 Drop」只部分落地 | 按 GAP-06 跟踪；`volatile`/`Atomic` 的 MIR 表达已存在（`Rvalue::Volatile*`/`Atomic*`），本章 §4.2 表未全量重生成 |
| P1-9 | 打印格式有 7 处缺陷（§4.4 表） | 可读性；`ptr_offset` 丢操作数最严重 | OQ-09-2 |
| P2-1 | 无 MIR 解释器（差分测试做不了） | 原文档 §9-2「解释器差分」未落地 | 15 章/17 章规划 |

> **校准说明（2026-12-14）**：本章 §4–§6 的 `文件:行` 与行数多为第 1 轮（2026-12-11）口径，当前 checkout 已显著变化（如 `lower.rs` 约 3800 行、`verify.rs` 约 700 行）；本次大改只校正 D70 / 越界 / Drop / 验证器语义，**不逐行重标**。§4.2 指令表同理未全量重生成。

---

## 9. 开放问题（OQ）

| 编号 | 问题 | 影响 | 建议 |
|---|---|---|---|
| **OQ-09-1** | `Terminator::CallThen`（把 call 当终结符）要不要做？ | 影响将来内联/Drop 插入的位置 | 倾向**不做**：`Rvalue::Call` + 后续 `Assign` 已够 |
| **OQ-09-2** | `--emit-mir` 的 7 处打印缺陷（§4.4）修不修？ | 修就要改 5 条测试；不修则 `ptr_offset`/`Repeat` 基本读不出信息 | 建议**一次修完**并把测试改成快照（T-12） |
| **OQ-09-3** | DCE 的 `DceStats` 要不要暴露成 `lanc --stats`？ | 可观测性；CI 可监控"删了多少" | 建议加（只打印，不影响语义） |
| **OQ-09-4** | `SwitchInt` 判别式允许 `Constant` 吗？现在验证器只检查 `Copy` 的 place 类型 | 常量判别式会跳过类型检查（`verify.rs:152-163`） | 要么补检查，要么在降级器里禁止 |
| **OQ-09-5** | `Unreachable` 放在 `SwitchInt` 的 `otherwise` 里安全吗？ | 若穷尽性在 HIR 检查有 bug，运行期就是 UB | debug 构建把 `Unreachable` 降成 `panic()`，release 保持 `unreachable` → `D19+（待评审）` |
| **OQ-09-6** | `StorageLive/Dead` 要不要"精确到词法作用域"（而不是函数出口统一配平）？ | 借用诊断精度（10 章）与 `Drop` 落点 | 验证器已 CFG 化（P0-24），可做；当前 `lower.rs` 仍在函数出口统一配平 + `emit_return` 新开 exit 块（已非必需） |
| **OQ-09-7** | MIR 要不要带 `!dbg` / 源码位置？ | 调试信息（12 章 DWARF）需要 | 现在只有 `MirFn.span`；语句级 `Span` 建议留到 L7 前 |

> **编号说明**：19 章已占用 `OQ-01..OQ-18`。本章新增的开放问题用**章前缀临时编号** `OQ-09-n`，等 19 章统一分配正式编号后替换（19 章 §5.1 要求 OQ 集中在 19 章）。

---

## 10. 交叉引用

| 方向 | 章/文档 | 关系 |
|---|---|---|
| 上游 | 原文档 §4（值/地点/MIR/硬规则） | 本章 §2/§3/§4 的来源；C-1 已修（P0-24） |
| 上游 | 原文档 §8.1（管线）、§8.2b（DCE）、§9（测试 16/17/18 条） | §3.1、§5.7、§7.2 |
| 上游 | `docs/l2/mir-design.md` | 初版形状；本章 §4.6 列出它与仓库的 7 处差异 |
| 上游 | `docs/l4/checked-arithmetic-design.md` | 失败块形状（§4.3）、"`Assert` 不能是块内语句"（C-2） |
| 同层 | 06 章（类型系统/`layout_of`） | `Projection.offset`/`stride`、`EnumPayload.offset` 的唯一来源 |
| 同层 | 08 章（HIR 与类型检查） | 降级输入；`E-LIT-RANGE`/`E-INFER-AMBIGUOUS` 在那侧 |
| 下游 | **10 章**（借用/能力/域） | 读本章 MIR：`Rvalue::Ref` 登记借用、`StorageDead` 释放、`Assign` 查冲突 |
| 下游 | **11 章**（失败语义） | 陷阱块 → `l.panic` → `#[panic_handler]` 的链接契约；整数矩阵 |
| 下游 | 12 章（代码生成/ABI） | 每条指令的 LLVM 映射、`bool` 的 `br i1` 优化、聚合整体搬运 |
| 下游 | 15 章（测试策略） | §7.2 的测试补全计划、fuzz、差分 |
| 决策 | 19 章 / 22 章 | C-1 已修（P0-24）；C-2/C-3 保留；P0-3（`-MIN`）见 11 章 C-11-1；**GAP-01/02 已关闭（第 133/138 轮）**，剩余 GAP-03/07 等；OQ-09-1…OQ-09-7 待登记 |

<!-- TODO-ROUND2（第 4 轮已收口至 20 章 §4.6，原清单保留）： ① 把 §6.2 的 worklist 算法与 §5.6 检查表合并成"验证器规范"独立小节；② 补 §4.2 每条指令的"降级成本"列（INV-04 要求每个构造能说清代价）；③ 补 `--emit-mir` 全量快照（T-12）作为本章附录；④ 与 10 章对齐"借用检查读哪些指令"的清单（`Asm`/`Call` 目前不登记借用，需交叉确认）。 -->

---

