# GAP-03（P0）字段级混合路径扩展：Box `*` 路径的字段级运行时 drop 标志——`p.b.s` / Box 根 `b.s` 条件 move 不再泄漏（内层字段守卫析构 + `free` 外壳）；`p.b` 整 Box / `p.b.s` / `b` 覆盖按 flag 防双 free；`box_field_move.rs` 2→4；测试 1667→1669；H3 仍过

> 台账：**B2** `docs/l9.5/mainline-40-rounds-2026-12-20-b2.md` R10（用户 2026-12-20 约 21:5x：清除旧批次待发送自动目标、重开 40 轮 B2 R1–R40、每轮结束自动下一轮）；起点 HEAD `49640a7`（B2-R9 收口）。
> 性质：**GAP-03（P0）字段级混合路径扩展（Box `*` 路径）**（`crates/l-mir/src/lower.rs`；`l-borrow` 零改动——move_check 的 `<fflag>`/`Free` 机制已按 MIR 路径通用）→ 按 D91 本地 **precheck + 全量门 + 完整 conformance**。
> 诊断码仍 **102**（零新码；复用 `E-USE-AFTER-MOVE`/`E-DROP-REF`/`E-MOVE-OUT-OF-REF`/`E-DOUBLE-DROP`）；内建名仍 **32 行**；**测试 1667 → 1669（+2：`box_field_move.rs` 2→4）**。

## 1. 背景（B2-R9 边界 → R10）

- R9 落地字段级运行时 drop 标志 `<fflag:#根:名.路径>`，但**明确排除 Box/Ref 路径**：`field_path_pure` 遇 Box 返回 false → 根记 `impure` → 不做字段 flag；边界登记「`p.b.s`、Box 根 `b.s` 条件 move → c=false 可能泄漏、不双 free」。
- 原因：Box 的 `move_key`/move_check `place_key` 用 `*` 段（`p.b.s` → `["b","*","s"]`，Box 根 `b.s` → `["*","s"]`），R9 的 HIR 路径 `["b","s"]` 与之错位；且 Box 整棵 `Drop` 会与移出字段重复析构（`emit_field_drops` R18 对 Box 部分移出是「内层剩余字段 + `Free` 外壳」）。
- 本刀把 R9 的候选/标志/守卫机制**推广到 Box `*` 路径**（含 Box 根、Box 字段内层、嵌套、整 Box 条件 move、覆盖）。

## 2. 设计（B2-R10）

### 2.1 路径归一化：`field_chain_mir_path`（替代 R9 `field_path_pure`/`impure`）
- HIR 字段链 → **MIR 路径**（与 `move_key`/`moved`/move_check `place_key` 同形）：沿类型走，遇 `Box(inner)` 先插入 `*` 段再取字段；`p.b.s` → `["b","*","s"]`；Box 根 `b.s` → `["*","s"]`；`p.b` → `["b"]`（终点 Box 允许——守卫按 Box 子树处理）。
- 遇 `&`/`&mut` 借用解引用（不拥有；移出本就被拒绝）或非 Struct/Tuple 字段 → `None`（该路径不做字段候选；不整根排除——其它纯字段仍可装 flag）。
- `note_field_cf` 记录归一化后的路径；嵌套每层 Field 仍记录（HIR `p.b` 内层 → `["b"]`；`p.b.s` → `["b","*","s"]`）；Box 根只有外层 `["*","s"]`（无 `["*"]` 候选；整 `*` 移出仍被 lower 拒绝）。
- `FlagScan` 去掉 `impure`；资格仍：owned+init、无整根条件消费、字段类型 `needs_drop`、任一条件使用（move/读/写）。

### 2.2 守卫递归的 Box 分支（`emit_guarded_children`）
- `TyData::Box(inner)`：
  - 无候选、无 moved 涉及 `*` 子树 → 整棵 `Drop`（drop glue 释放堆 + 内层，等价旧行为）；
  - 否则：`*` 子节点 = `place + Deref{ty: inner}`，`rel+["*"]`，复用 `emit_guarded_child` 递归（内层字段候选各自守卫；非候选按静态 moved 析构）→ 之后 `free(copy <box place>)` 释放外壳（与 `emit_field_drops` R18 同形：`Rvalue::Free{ptr: Copy(place)}`）。
- 调用方保证「Box 本体重仍在」：非候选 Box 节点在 `moved` 整棵/祖先 moved 时已跳过；候选 Box 节点（如 `["b"]`）guard=true 时 `sub_moved` 去掉前缀 moved（含 `["b"]`），走内层或整棵 `Drop`；guard=false 跳过（Box 已被整棵移走/析构）。
- 整 `p.b` 条件 move（`if c { let x: Box<Q> = p.b }`）：候选 `["b"]`；guard=true → 无内层候选/moved → `Drop(_p.b)` 整棵；guard=false 跳过；move 清 `["b"]` 与后代 flag。
- 清/置规则不变（`note_place_moved_field_flags`/`note_place_initialized_field_flags` 直接对 `move_key` 的 `*` 路径做前缀比较）：移动 `["b","*","s"]` 清 `["b","*","s"]`、不动 `["b"]`；移动 `["b"]` 清 `["b"]` 与全部后代；赋值 `p.b.s = new` 置 `["b","*","s"]`（及祖先 `["b"]`）；`p.b = box_new(..)` 置 `["b"]` 及后代；`p = ...` 全置 true。

### 2.3 move_check（零改动，验证通用性）
- `<fflag:#根:名.路径>` 解析按 `.` 切 → `*` 段自然成为路径段（`p.b.*.s` → `["b","*","s"]`）；`apply_flag_guards` 按 moved 路径前缀清除（`*` 一致）。
- `Free` 分支（R18）：`free(copy p.b)` 的 `place_key` 为 `["b"]`，moved 含 `["b","*","s"]` 不算 whole（`k.1.starts_with(dp)` 假）→ 不误报；guard=true 分支已清 `["b"]`/后代 → `free` 合法；Box 根 `free(copy b)`：`k.1=[]`，不 whole → 合法；整根/整 `*` 已移走仍报 `E-USE-AFTER-MOVE`。

## 3. 行为（探针 + 测试；两路 `--run` exit 0；MIR 形状已核）
| 形态 | 结果 |
|---|---|
| `p.b.s` 条件 move（`P { b: Box<Q>, k: String }`；`Q { s: String, t: String, n: i64 }`）c=false/true | run 0；MIR：守卫 `switch _9`（`["b"]`）→ 内层 `switch _10`（`["b","*","s"]`）→ `drop(_2.b.*.s)`、`free(copy _2.b)`；`drop(_2.b.*.t)`（未移走兄弟照常析构）；`drop(_2.k)` |
| Box 根 `b.s` 条件 move | run 0；MIR：`switch _6` → `drop(_2.*.s)`、`free(copy _2)` |
| 互斥：`if c { p.b.s } else { p.k }` | run 0；两 flag/两守卫；`_2.k`/`_2.b.*.s` 各自守卫；`free` 按 `["b"]` 守卫 |
| 整 Box 条件 move：`if c { let x: Box<Q> = p.b }` | run 0；MIR：`switch _9` → `drop(_2.b)` 整棵 / 跳过 |
| 嵌套：`w.p.b.s`（`W { p: P, z: i64 }`） | run 0；MIR：`drop(_2.p.b.*.s)` + `free(copy _2.p.b)` |
| `p.b.t` 条件 move（第二 owned 字段；`s` 未移走） | run 0；c=false 时 `s`/`t` 均析构；c=true 时 `t` 移走、`s` 照常析构；MIR `.b.*.t)` 守卫 |
| 覆盖内层：条件 move 后 `p.b.s = new` | run 0；旧值按 flag 守卫（c=true 跳过，c=false 析构）+ 置 true；无双 free |
| 覆盖整 Box：条件 move 后 `p.b = box_new(..)` | run 0；旧 Box 守卫 + `free` 后赋新；无双 free |
| 覆盖 Box 根：条件 move 后 `b = box_new(..)` | run 0；守卫 + `free` 旧壳 + 置 true |
| 条件 move 后读 `p.b.s` / `b.s` / 整 `p.b` 移出后读 `p.b.n` / `drop(b)`（条件移出后） | `E-USE-AFTER-MOVE` |
| `drop(p.b)`（Box 字段显式 drop） | `E-DROP-REF`（「实参必须是直接局部变量」；未变） |
| 直线 Box 移出（`let s = b.s` 等，非条件） | 不变（`box_field_move.rs` 既有 2 测试全过） |

## 4. 测试（`box_field_move.rs` 2→4；测试 1667→1669；bins 126）
- **`box_path_conditional_field_move_uses_drop_flags`**：`field`（`p.b.s`）、`root`（Box 根 `b.s`）、`two`（`p.b.s` vs `p.b.t`? 实为 `p.b.s` vs `p.k`）、`whole`（整 `p.b`）、`nested`（`w.p.b.s`）、`tfield`（`p.b.t`，兄弟 `s` 照常析构）；两路 `--run` exit 0；MIR 断言：`.b.*.s)` ≥2、`.b.*.t)` ≥1、`free(copy _` ≥3、`switch copy _` ≥10、`= const false` ≥4。
- **`box_path_conditional_move_overwrite_and_boundaries`**：`overwrite_inner`（`p.b.s = new`）、`overwrite_box`（`p.b = box_new(..)`）、`overwrite_root`（`b = box_new(..)`）两路 run 0；负例 5：条件 move 后读 `p.b.s`/`b.s` → `E-USE-AFTER-MOVE`；整 `p.b` 移出后读 `p.b.n` → `E-USE-AFTER-MOVE`；条件移出后 `drop(b)` → `E-USE-AFTER-MOVE`；`drop(p.b)` → `E-DROP-REF`。
- **回归**：`init_flow` 8、`box_heap`、`box_field_move` 4、`checks` 383/1 ignored、`move_borrow`、`nll` 2、`field_moves` 3、`enum_drop` 3、`partial_init` 2、`array_init` 2、`tuple_syntax` 3、`tuple_struct` 2、`real_bench` 5、`closure_owned_capture` 3、`ref_container_borrow` 2、`for_borrow` 2、`hashmap` 5、`target32_*`、`user_addr_limit_32` 3、`cli` 64、`fmt` 7、`test_cmd` 26、`dap` 107 全过；`l-frontend`/`l-types`/`l-hir`/`l-mir`/`l-borrow`/`l-codegen-llvm` 全过。
- `evidence-counts -Update`：bins **126**、tests **1673**、ignored 6、cargo-passed **1667**、门预期 **1669** = manifest ✓。

## 5. 性能/H3（B2-R10 后）
`scripts\stress-h3.ps1 -Scale 1.0`（2026-12-21 02:5x）：10k-fn 2.03s/179.1MB；10k-fields 0.24s/4.7MB；**100k-lines 1.96s/251.7MB**（预算 10s/2048MB）；200-deep 0.25s exit1；many-blocks-4k 0.73s/59.3MB；test 5.26s；**H3 STRESS PASSED**（硬预算下）。R10 只改 Box 路径候选归一化/守卫分支（Box 相关代码），H3 用例无 Box；100k 行 1.89→1.96s（噪声内）；readall 40k 无字段不受影响（R7 边界 ~14.9s）。

## 6. precheck、门、提交（回填）
- 测试数：1667 → **1669**（+2）；诊断码 **102**；内建名 **32 行**。
- precheck（2026-12-21 02:53:26–02:58:27，≈300.5s；开跑 HEAD `49640a7`（B2-R9 收口；修复 AI 窗口 423–462 已收尾；D91 门中只读/待命）+R10）：musl 0、crates 0、lanc 定向 0、**clippy 0**、fmt 0、evidence-counts 0 → **66 行 / 984 passed / 0 failed / 1 ignored**（`box_field_move` 4、`init_flow` 8、`checks` 383/1 ignored、`box_heap` 5、`move_borrow`、`nll` 2、`field_moves` 3、`enum_drop` 3、`partial_init` 2、`array_init` 2、`tuple_syntax` 3、`tuple_struct` 2、`real_bench` 5、`closure_owned_capture` 3、`ref_container_borrow` 2、`for_borrow` 2、`hashmap` 5、`target32_heap` 2、`target32_layout` 3、`user_addr_limit_32` 3、`cli` 64、`fmt` 7、`test_cmd` 26、`dap` 107、`l-frontend`/`l-types`/`l-hir`/`l-mir`/`l-borrow`/`l-codegen-llvm` 等；未含 conformance 15）。
- **官方门尝试 1 通过（2026-12-21 02:58:27–03:09:13，≈646.1s；开跑 HEAD `49640a7`（B2-R9 收口；树含 R10 未提交改动；D91 门中修复 AI 只读/待命 → 窗内无提交）**：**exit 0 / 1669 passed / 0 failed / 6 ignored / 143 行 / 646.1s / `QUALITY GATE PASSED` / 门后孤儿 0**；fmt 0、clippy 0、Linux musl 过；QEMU boot smoke + H1 fuzz；**`box_field_move` 4、`init_flow` 8、`checks` 383/1 ignored、`conformance` 15（完整）、`box_heap` 5、`tuple_syntax` 3、`tuple_struct` 2、`real_bench` 5、`nll` 2、`cli` 64、`dap` 107、`fmt` 7、`test_cmd` 26 等；`evidence counts` 步骤门内执行 → `EVIDENCE COUNTS OK`**。**P-51**：窗内无提交（`49640a7..HEAD` 空；修复 AI 窗口 423–462 已收尾待命）→ 无需 P-51 复跑（门即稳定树）→ **最终 1669 = 门 1669 + 0**（R9 1667 + `box_field_move` +2）。**D91 实测**：precheck 1 次 + 门 1 次；无门重试/无并发 flake；门 646.1s；一次通过；conformance 完整。
- **P-51**：窗内无提交 → 无需 P-51 复跑（门即稳定树；R10 改动在门快照工作树内）；见上。
- 最终：**1669 = 门 1669 + 0**；**提交**：**`0479ed1`**（`l-mir/src/lower.rs`、`lanc/tests/box_field_move.rs` 2→4、`evidence-counts.json`、R10 证据、P-89、21 §322、22 GAP-03、17 GL-04a、三环 + 状态提交）；CI：R9 `49640a7` ci+release success（`e1286a4` 无 runs）；**R10 `0479ed1` 推送后 pending（B2-R11 回填）**；**门后孤儿 0**。

## 7. 边界（如实）与后续
- **仍不做字段 flag**：`&`/`&mut`/裸指针借用解引用路径（`field_chain_mir_path` 返回 None；移出本就被拒绝；`p.r.a` 读无候选）；根有整根条件消费 + 字段使用（交 R4/边界）；**未初始化声明根**（R19 `<init-flag>` 管整根；字段条件 move 仍旧路径，c=false 可能泄漏）；**数组元素/动态下标**条件 move（`p.arr[0]`；c=false 元素泄漏、不双 free；动态下标移出仍不支持）；循环携带/混合分支后继续使用 → `E-USE-AFTER-MOVE`；`drop(p.s)`/`drop(p.b)` 仍 `E-DROP-REF`；`drop(p)`/`drop(b)` 与字段 move 混用仍 `E-USE-AFTER-MOVE`。
- **Box 特有限制**：整 `*b` 的非 Copy 值移出仍 `E-UNSUPPORTED`（用 `box_take(b)` 或字段级移出）；`Box<dyn Trait>`/`Box<&T>` 等元素限制不变；**`Box<Box<Q>>` 多级 `*` 路径**：归一化/守卫递归按 `*` 多段设计支持，但**未单独测试**；`Box<Vec<T>>`/`Box<(String,String)>` 字段路径：元组内层按数字段支持（未单独测）；Box 字段级移动后的 `for` 遍历/更广别名未测。
- **验证口径**：泄漏修复以 **MIR 守卫/free 形状 + 路径分析 + 两路 run（覆盖/整根防双 free）** 为证据；**未做运行期分配计数**（无该内建/无 malloc hook）→ 不宣称运行期零泄漏实测；守卫结构已人工核对并断言。
- 仍缺（D90 全部 1.0 必做）：GAP-03 FnMut/FnOnce/动态下标元素移出/`*r` 引用 T/自定义迭代器/字段级未初始化根混合/OQ-U-07/08/09/线程锁 SMP；GAP-07 `validate`/EFAULT/页表/CR3/32 位 hosted-内核堆/`cap_revoke_all(domain)`/TOCTOU/DMA；GAP-25 H3 连续夜间/Linux 宿主原生全量/多机 RSS/parser 形式等价/liveness worklist（readall 40k 14.9s）；GAP-19/GL-04f 余项（`if let`/`while let`/`let ... else`/`for (a,b)`/元组·结构体模式 match/单元素元组/模式糖/`fmt` 折行）；GL-11c 余项；GL-11a/b/d/f–k；GL-08/09/10；手册/dogfood/契约；COMMON-01。
- **GAP-03 仍 🟡（字段级含 Box `*` 路径已做；未初始化根/数组元素/FnMut 等余项仍在）；GAP-07/25/30 仍 🟡；GAP-19/GL-04f 仍 🟡；Gate-L 未过、无发布**；诊断码 **102**；测试 **1669**。
