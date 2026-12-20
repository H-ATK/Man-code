# GAP-03（P0）字段级混合路径：字段级运行时 drop 标志——`if c { let x = p.s }` 不再在 c=false 路径泄漏 p.s；两路守卫析构、覆盖/整体重赋值按 flag 防双 free、move_check 识别 `<fflag>` 守卫；`init_flow.rs` 6→8；测试 1665→1667；H3 仍过

> 台账：**B2** `docs/l9.5/mainline-40-rounds-2026-12-20-b2.md` R9（用户 2026-12-20 约 21:5x：清除旧批次待发送自动目标、重开 40 轮 B2 R1–R40、每轮结束自动下一轮）；起点 HEAD `c7d56a5`（B2-R8 收口）。
> 性质：**GAP-03（P0）字段级混合路径**（`crates/l-mir/src/lower.rs`、`crates/l-borrow/src/move_check.rs`、`crates/lanc/tests/init_flow.rs`）→ 按 D91 本地 **precheck + 全量门 + 完整 conformance**。
> 诊断码仍 **102**（零新码；复用 `E-USE-AFTER-MOVE`/`E-DOUBLE-DROP`/`E-DROP-REF`/`E-CALL-ARITY` 等）；内建名仍 **32 行**；**测试 1665 → 1667（+2：`init_flow.rs` 6→8）**；H3 scale1 仍过（100k 行 1.89s）。

## 1. 背景（B2-R9 前）

- R4（B2）为**整根**混合路径装了 `<drop-flag:#根:名>`：`if c { drop(s) } else { s = new }` 等整根条件消费不再泄漏/双 free；但明确要求「无字段/下标/解引用使用」→ **字段级混合路径未做**。
- 字段级条件 move 实况（`30c05ef`/R7 探针，MIR）：`struct P { s: String, t: String, n: i64 }; let p = P(...); if c { let x: String = p.s; ... } return p.n`：
  - 修复前 MIR 只有 `drop(_x)`，**没有任何 p/p.s 的 Drop 或守卫** → c=false 路径 `p.s` **永久泄漏**（c=true 路径 x 接管；statil `moved` 是流不敏感并集 → 作用域末按「s 已移走」跳过全部字段析构）。
  - 显式 `drop(p.s)` 仍 `E-DROP-REF`（「实参必须是直接局部变量」）——不能靠用户显式 drop 规避。
  - 覆盖 `if c { let x = p.s }; p.s = new` 旧代码允许（move_check 重新初始化），但旧值析构无条件 → c=true 会**双 free**（本刀必须同时按 flag 守卫旧值析构，否则修泄漏反而引入双 free）。
- R19 未初始化声明根的 `<init-flag>` 只覆盖整根；R4 候选根要求无字段投影 → 字段路径完全无运行期标志。

## 2. 设计（B2-R9）——字段级运行时 drop 标志（`<fflag:#根:名.路径>`）

### 2.1 候选扫描（`FlagScan` 扩展 + `field_flag_candidates`）
- `FlagScan` 新增：`cf_fields: HashSet<(根HIR局部, Vec<String>)>`（**条件/循环内**的纯字段链使用）、`tys`（根类型）、`impure: HashSet<u32>`。
- 纯字段链 = HIR 嵌套 `Field{base,name}` 到 `Local`（`x.a.b`）；含 `Index`/`Slice`/`Deref` → 非纯。**路径不穿/不落在 Box/Ref**（`field_path_pure`：根或任一中间/终点字段类型为 `Box`/`Ref` → 非纯）；非纯使用把根记入 `impure`。
- 字段候选：字段类型 `needs_drop` 且 `cf`（条件/循环/`match` arm 内）。**任意条件使用（move/读/写）** 都算候选（保守：读 → flag 恒 true → 照常析构，语义不变；move → 清 false）。嵌套路径的每一层 Field 表达式都记录（如 `p.q.a` 记 `["q","a"]` 与 `["q"]`）；`["q"]` 是安全网：当整 `q` 在一条路径被移走、另一路径只移 `q.a` 时需要分别的 flag。
- 根资格：`owned && init`（`let x = ...` 或参数；**不含** `let mut x: T` 未初始化声明——那里由 R19 根 flag 管）；**无整根条件消费**（`cf_use`/`cf_drop`——交给 R4 整根标志/边界）；**非 impure**（Box/Ref 路径）。
- 误判只多守卫（语义等价）；漏判/排除保持旧行为（保守/泄漏），**不引入新 UB**。

### 2.2 安装/清/置（`lower.rs`）
- 根初值存好（`let` 末）或参数入口 → `install_field_flags`：每个候选路径一个 bool 局部 `<fflag:#mir根:名.路径>`（初值 `true`），在根**之后**分配；`drop_flag_locals=true` → `release_*` 第一轮跳过、**根析构之后**第二轮 StorageDead（守卫读 flag 在根之前）。与 R4 `<drop-flag>`/R19 `<init-flag>` 互斥（候选根不同）。
- `mark_place_moved`/`mark_local_moved` → `note_place_moved_field_flags`：移动 Q 清 flag 当 `F == Q` 或 `Q` 是 `F` 的前缀（整棵子树移走；移动祖先也清后代）；移动后代不清祖先。
- `mark_place_initialized` → `note_place_initialized_field_flags`：赋值 Q 置 true 当 `F == Q`、`F` 是 `Q` 前缀（祖先仍在）、或 `Q` 是 `F` 前缀（子树整体重赋值 → 后代有值）；整根赋值置全部 true。
- 状态（`field_flags`/`field_flag_roots`/`field_flag_candidates`）在 `Lower::new()` 初始化；`lower_body` 预扫描一次。

### 2.3 守卫析构（递归，`emit_guarded_field_drops`/`emit_guarded_children`/`emit_guarded_child`）
- 作用域末（`emit_remaining_drops` 的字段候选根入口；`return` 经 `release_all_locals` 同路）与**覆盖旧值**（`drop_old_for_assign` 的字段候选树入口）走同一递归：
  - 候选节点 F：`switch flag_F { 0 → else ; otherwise → then }`；**then（flag=true）**：析构 F 子树，但——(i) 候选后代各自再守卫；(ii) 静态 `moved` 后代跳过（且忽略「F 自身/祖先」的静态 moved——那是条件 move 的并集）；(iii) 其余子节点静态 Drop（逆声明序）。**else（flag=false）**：不析构。
  - 非候选节点：祖先整根 moved → 跳过；自身整根 moved → 跳过；有候选/有 moved 后代 → 递归；否则 `needs_drop` → 静态 Drop。
  - 支持 Struct / Tuple / Array（`#i` 段，逆序）；Box/Ref 不做候选（根 impure 排除）。
- 语义：c=true → move 清 flag → 守卫跳过（x 接管）；c=false → flag 仍 true → 守卫析构 → **不再泄漏**；两分支互斥（`if c { s } else { t }`）按各自 flag；覆盖 `p.s = new`：旧值按 flag 守卫（c=true 时 flag=false → 跳过，避免双 free；c=false 时 true → 析构），随后置 true；整根 `p = new`：旧值守卫 + 全 flag 置 true。
- 整根 moved（`p` 整体 move/drop）时 `note_place_moved_field_flags(root, [])` 清全部；`emit_remaining_drops` 见 root moved → 早退（整根语义）。

### 2.4 move_check 识别字段标志（`l-borrow/src/move_check.rs`）
- 解析 `<fflag:#根:名.路径>` → `(flag, root, path)`；`SwitchInt` 判别为 fflag：flag=true 分支（非 0 / otherwise 目标）入口 `apply_flag_guards` **清除路径本身或其后代的 may-moved 项**（整根 `<init-flag>`/`<drop-flag>` 仍清该根全部项，语义不变）。
- 这样守卫 `drop(p.s)` 在 flag=true 分支不被静态并集误报 `E-DOUBLE-DROP`；else（flag=false）分支保持 moved；**分支汇合后仍按 may-moved 保守** → 混合分支后继续用 `p` 仍 `E-USE-AFTER-MOVE`（与 R4 整根同等边界；不引入漏报）。

## 3. 行为（已验证：`init_flow.rs` 新 2 + 探针；两路 `--run` 均 exit 0）
| 形态 | 结果 |
|---|---|
| `if c { let x: String = p.s; ... }`；c=false/true 两路 run；MIR 有 `switch copy _flag` + `drop(_2.s)`（守卫）与 `= const false`（move 清 flag） | run 0；守卫形状 ✓ |
| 互斥字段：`if c { let x = p.s } else { let y = p.t }` | run 0；两 flag + 两守卫 + 各自 move 清 flag |
| 嵌套：`p.q.a` / `p.q.b`（分支）；`p.q` 整字段条件 move；`let x: String = p.q.a` | run 0 |
| 元组：`t.1.0` 条件 move（嵌套元组）；`t.0` | run 0 |
| 3 字段三分支（`if x==0 {a} else if x==1 {b} else {c}`） | run 0 |
| 参数根：`fn f(p: P, c: bool) { if c { let x = p.s } ... }`（入口装 flag） | run 0 |
| 只读条件字段：`if c { k = string_len(p.s) }`（无 move：flag 恒 true） | run 0；照常析构 |
| 覆盖：条件 move 后 `p.s = new`；嵌套 `p.q.a = new`；整根 `p = P(new,new,n)` | run 0；旧值按 flag 守卫（不双 free）、新值置 true |
| 早返回：`if c { let x = p.s; ...; return 7 }`；`match t { 0 => take(p.s), _ => 0 }` | run 0；`return`/match arm 的释放走守卫 |
| 直线 move（`let x = p.s` 非条件） | 不变（静态剩余字段析构）；run 0 |
| 条件 move 后读同字段 `return string_len(p.s) as i64` | `E-USE-AFTER-MOVE`（保守） |
| 混合分支后使用（`if c { x = p.s } else { p.s = new }; return len(p.s)`） | `E-USE-AFTER-MOVE`（保守） |
| 循环携带条件字段 move（`for i in 0..3 { if i==2 { let x = p.s } }` 后用 p） | `E-USE-AFTER-MOVE`（回边 may-move；不引入 UB） |
| `drop(p.s)`（显式字段 drop） | `E-DROP-REF`（「实参必须是直接局部变量」；未变） |
| **Box 字段路径**（`p.b.s`；`Box<Q>` 根 `b.s`） | 根 impure → **不做字段 flag**（旧行为：c=false 可能泄漏、**不双 free**；两路 run 0）——边界 |
| **数组元素条件 move**（`p.arr[0]`） | 候选 `arr` 守卫不会被「元素 move」清（`arr` 仍在）；c=false 元素泄漏、不双 free；run 0——边界 |
| 字段/元组结构体路径段 | 元组 `"0"/"1"` 已测；元组结构体同段名同机制（未单独测） |

## 4. 测试（`init_flow.rs` 6→8；测试 1665→1667；bins 126）
- **`conditional_field_move_uses_field_drop_flags`**：两字段互斥、嵌套 `w.q.a/b`、嵌套元组 `t.1.0`、三分支三字段、参数根、只读条件字段；`--run` 两路 exit 0；MIR 断言：字段守卫 drop（`.s)`/`.t)`/`.a)`/`.b)`/`.c)` ≥ 2/2/1/1/1）、`= const false` ≥ 6（move 清 flag）、`switch copy _` ≥ 10（字段/整根守卫）。
- **`conditional_field_move_overwrite_and_boundaries`**：正例（覆盖 `p.s = new`、嵌套 `w.q.a = new`、整根重赋值、早返回、match arm move）两路 run 0；负例 4（条件 move 后读 → `E-USE-AFTER-MOVE`；混合分支后使用 → `E-USE-AFTER-MOVE`；循环携带 → `E-USE-AFTER-MOVE`；`drop(p.s)` → `E-DROP-REF`）；Box 字段边界（两路 run 0，不双 free）。
- 回归：`checks` 383/1 ignored、`init_flow` 8、`move_borrow`、`nll` 2、`field_moves` 3、`box_heap` 5、`box_field_move` 2、`enum_drop` 3、`partial_init` 2、`array_init` 2、`tuple_syntax` 3、`tuple_struct` 2、`real_bench` 5、`closure_owned_capture` 3、`ref_container_borrow` 2、`for_borrow` 2、`hashmap` 5、`target32_*`、`user_addr_limit_32` 3、`cli` 64、`fmt` 7、`test_cmd` 26、`dap` 107 全过；`l-frontend`/`l-types`/`l-hir`/`l-mir`/`l-borrow`/`l-codegen-llvm` 全过。
- `evidence-counts -Update`：bins **126**、tests **1671**、ignored 6、cargo-passed **1665**、门预期 **1667** = manifest ✓。

## 5. 性能/H3（B2-R9 后）
`scripts\stress-h3.ps1 -Scale 1.0`（2026-12-21 02:2x）：10k-fn 2.02s/182.0MB；10k-fields 0.26s/4.7MB；**100k-lines 1.89s/251.6MB**（预算 10s/2048MB）；200-deep 0.24s exit1；**many-blocks-4k 0.73s/59.6MB**；test 5.20s；**H3 STRESS PASSED**（硬预算下）。字段候选扫描对无字段的大函数多一遍线性扫描：100k 行 2.05s→1.89s（噪声内）；readall 40k 无字段，不受字段标志影响（R7 边界：仍 ~14.9s）。

## 6. precheck、门、提交（回填）
- 测试数：1665 → **1667**（+2）；诊断码 **102**；内建名 **32 行**。
- precheck（2026-12-21 02:27:35–02:32:13，≈277.7s；开跑 HEAD `c7d56a5`（B2-R8 收口；修复 AI 窗口 423–462 已收尾；D91 门中只读/待命）+R9）：musl 0、crates 0、lanc 定向 0、**clippy 0**、fmt 0、evidence-counts 0 → **66 行 / 982 passed / 0 failed / 1 ignored**（`init_flow` 8、`checks` 383/1 ignored、`move_borrow`、`nll` 2、`field_moves` 3、`box_heap` 5、`box_field_move` 2、`enum_drop` 3、`partial_init` 2、`array_init` 2、`tuple_syntax` 3、`tuple_struct` 2、`real_bench` 5、`closure_owned_capture` 3、`ref_container_borrow` 2、`for_borrow` 2、`hashmap` 5、`target32_heap` 2、`target32_layout` 3、`user_addr_limit_32` 3、`cli` 64、`fmt` 7、`test_cmd` 26、`dap` 107、`l-frontend`/`l-types`/`l-hir`/`l-mir`/`l-borrow`/`l-codegen-llvm` 等；未含 conformance 15）。
- **官方门尝试 1 通过（2026-12-21 02:32:13–02:42:57，≈644.1s；开跑 HEAD `c7d56a5`（B2-R8 收口；树含 R9 未提交改动；D91 门中修复 AI 只读/待命 → 窗内无提交）**：**exit 0 / 1667 passed / 0 failed / 6 ignored / 143 行 / 644.1s / `QUALITY GATE PASSED` / 门后孤儿 0**；fmt 0、clippy 0、Linux musl 过；QEMU boot smoke + H1 fuzz；**`init_flow` 8、`checks` 383/1 ignored、`conformance` 15（完整）、`tuple_syntax` 3、`tuple_struct` 2、`real_bench` 5、`nll` 2、`cli` 64、`dap` 107、`fmt` 7、`test_cmd` 26 等；`evidence counts` 步骤门内执行 → `EVIDENCE COUNTS OK`**。**P-51**：窗内无提交（`c7d56a5..HEAD` 空；修复 AI 窗口 423–462 已收尾待命）→ 无需 P-51 复跑（门即稳定树）→ **最终 1667 = 门 1667 + 0**（R8 1665 + `init_flow` +2）。**D91 实测**：precheck 1 次 + 门 1 次；无门重试/无并发 flake；门 644.1s；一次通过；conformance 完整。
- **P-51**：窗内无提交 → 无需 P-51 复跑（门即稳定树；R9 改动在门快照工作树内）；见上。
- 最终：**1667 = 门 1667 + 0**；**提交**：**`e1286a4`**（`l-mir/src/lower.rs`、`l-borrow/src/move_check.rs`、`lanc/tests/init_flow.rs` 6→8、`evidence-counts.json`、R9 证据、P-88、21 §321、22 GAP-03、17 GL-04a、三环 + 状态提交）；CI：R22 `44a02eb` ci+release success；B2 admin `f0cec6c` ci success；R1 `ab6fbe3` ci success；R2 `3ae47f2` ci+release success；R3 `e8890a5` ci+release success；R4 `4b95fa6` ci+release success；R5 `5789171` ci+release success、`a7a1a1b` failed（漏文件树）、`ba9f6d1` ci success；R6 `30c05ef` ci+release success（`4c507d9` 无 runs）；R7 `8781a14` ci+release success（`c625871` 无 runs）；R8 `c7d56a5` ci+release success（`f7b0dbd` 无 runs）；**R9 `e1286a4` 推送后 pending（B2-R10 回填）**；**门后孤儿 0**。

## 7. 边界（如实）与后续
- **不做字段 flag（保持旧行为/边界）**：
  - **Box/Ref 路径**（`p.b.s`、`Box<Q>` 根 `b.s`）：根记 impure → 无 `<fflag>`；条件移出在 c=false 路径仍可能泄漏（不双 free；两路 run 0）。原因：Box 整棵 Drop 会与「移出字段」的 `*` 路径重复析构，需专门 `*` 递归守卫（未做）。
  - **根有整根条件消费 + 字段使用**（`if c { let y = p }` 且另有 `p.s` 使用）：R4 整根候选要求无投影 → 不做整根 flag；字段候选见整根 cf_use → 不做字段 flag；保持旧行为（可能泄漏/无新 UB）。
  - **未初始化声明根**（`let mut p: P`；R19 `<init-flag>` 管整根）：字段条件 move 仍走旧路径（c=false 可能泄漏）——字段 flag 只装 `owned && init` 根。
  - **数组元素/动态下标条件 move**：`p.arr[0]` 条件移出时 `arr` flag 不清（arr 仍在）→ c=false 元素泄漏；动态下标元素移出本身仍不支持。
  - **循环携带 / 混合分支后继续使用**：`E-USE-AFTER-MOVE`（保守拒绝；不引入漏报/UB）。
  - 显式 `drop(p.s)` 仍 `E-DROP-REF`；`drop(p)` 与字段 move 混用：`drop(p)` 在字段 move 后 → move_check 仍 `E-USE-AFTER-MOVE`（未开放）。
- **验证方式**：泄漏修复以 **MIR 守卫形状 + 路径分析 + 两路 run（含覆盖/整根重赋值防双 free）** 为证据；未做运行期分配计数（无该内建/无 malloc hook）→ 不宣称「运行期零泄漏实测」；守卫结构已人工核对并断言。
- **候选保守性**：条件**读**字段也装 flag（恒 true、照常析构；多守卫/多 flag）；嵌套路径会为每层 Field 装 flag（安全网）；误判只增守卫，不漏析构。
- 仍缺（D90 全部 1.0 必做）：GAP-03 Box `*` 路径字段级混合/FnMut/FnOnce/动态下标元素移出/`*r` 引用 T/自定义迭代器/字段级未初始化根混合/OQ-U-07/08/09/线程锁 SMP；GAP-07 `validate`/EFAULT/页表/CR3/32 位 hosted-内核堆/`cap_revoke_all(domain)`/TOCTOU/DMA；GAP-25 H3 连续夜间/Linux 宿主原生全量/多机 RSS/parser 形式等价/liveness worklist（readall 40k 14.9s）；GAP-19/GL-04f 余项（`if let`/`while let`/`let ... else`/`for (a,b)`/元组·结构体模式 match/单元素元组/模式糖/`fmt` 折行）；GL-11c 余项；GL-11a/b/d/f–k；GL-08/09/10；手册/dogfood/契约；COMMON-01。
- **GAP-03 仍 🟡（字段级整根混合已做；Box/未初始化根/数组元素等余项仍在）；GAP-07/25/30 仍 🟡；GAP-19/GL-04f 仍 🟡；Gate-L 未过、无发布**；诊断码 **102**；测试 **1667**。
