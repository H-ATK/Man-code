# GAP-03（P0）静态常量下标链/嵌套数组（外层维静态）动态下标——`p.qs[0].a[i]`（`["qs","#0","a"]`）、`p.qs[1].a[i]`、`p.m[0][j]`/`m[0][j]`（`["m","#0"]`/`["#0"]`）、`p.arr[0][j]`（`["arr","*","#0"]`）元素级运行时 drop 标志：动态 move 清 `["qs","#0","a","#k"]`/`["m","#0","#k"]` 实际元素 + 静态通配；释放按元素守卫（嵌套数组两维）；**兄弟行 `p.qs[1].a[0]` / 兄弟字段 `p.qs[0].k`/`p.k` 动态 move 后仍可用**；`p.qs[0].a[i] = new`/`m[1][j] = new` 按 flag 守卫旧值并只置实际元素；外层动态 `m[i][j]`/`p.qs[i].a[j]` 仍边界；`array_elem_flags.rs` 8→10；测试 1684→1686；H3 仍过；**本轮结束后按用户指示暂停**

> 台账：**B2** `docs/l9.5/mainline-40-rounds-2026-12-20-b2.md` R20（用户 2026-12-20 约 21:5x：清除旧批次待发送自动目标、重开 40 轮 B2 R1–R40、每轮结束自动下一轮；**用户 2026-12-21 约 08:1x 指示「本轮结束后先暂停」** → R20 收口后暂停，B2-R21 待用户恢复）；起点 HEAD `244cf8a`（B2-R19 收口）。
> 性质：**GAP-03（P0）动态下标元素级扩展**（R16 根数组 → R17 字段数组 → R18 Box 链 → R20 静态常量下标链/嵌套数组静态外维；`crates\l-mir\src\lower.rs`）→ 按 D91：**precheck + 全量门 + 完整 conformance**（P0 轮）。
> 诊断码仍 **102**（零新码）；内建名仍 **32 行**；**测试 1684 → 1686（+2：`array_elem_flags.rs` 8→10）**；文法仍 69/95/17。

## 1. 背景（R17/R18 边界 → R20）

- R17 字段数组 `p.a[i]`、R18 Box 链 `p.arr[i]` 已做；但**基路径含常量下标 `#i`** 的仍边界：
  - `field_chain_path(base)` 对 `p.qs[0].a`（base 含 `Index` 常量 0）返回路径 `["qs","#0","a"]`，R17/R18 的 `dyn_base_mir_path`/`walk_field_chain` 见 `#i` 直接跳过 → `p.qs[0].a[i]` 整根保守（整根 `p` moved → 其余元素泄漏；兄弟 `p.k`/`p.qs[1]` 不可用）；
  - `p.m[0][j]`（`m: [[T;N];M]`，外层常量 0、内层动态 j）、`a[0][j]`、Box 内嵌套数组 `p.arr[0][j]` 同；
  - 外层动态 `m[i][j]`：base 是动态下标 `m[i]`，`field_chain_path` 返回 None → 不进 flags（整根保守，边界）。
- R20：把基路径推广到**含静态常量下标 `#i` 段**（外层维静态）；嵌套数组两维守卫复用 R11/R12 递归 Array 臂；外层动态仍边界。

## 2. 设计（B2-R20）——基路径含 `#i` 段

- **`walk_field_chain`**（R18 支持 `*`）：新增 `#i` 段——先剥离 Box 链（`*`），当前类型须 `Array{elem,len}` 且 `idx < len` → 记 `(seg, elem)`、`ty = elem`；越界/非数组 → None。
- **`dyn_base_mir_path`**：`hpath` 允许 `#i`：循环内遇到 `#i` → 剥离 Box 链 → `Array{elem,len}` 且 `idx < len` → `mir.push("#i")`、`ty = elem`；走完再剥离 Box 链，末类型须 owned Array（elem needs_drop、len>0）。例：`p.qs[0].a[i]` → `["qs","#0","a"]`；`p.m[0][j]` → `["m","#0"]`；`p.arr[0][j]`（`arr: Box<[[String;2];2]>`）→ `["arr","*","#0"]`；根 `a[0][j]` → `["#0"]`；`p.m[0][j]` 中 `p.m` 为 `[[String;2];2]`（外层数组）→ `["m","#0"]`。
- **安装**（R17 起不变）：`install_dynamic_elem_bases` 用更新后的 `walk_field_chain` 解析基路径 → 元素路径 `P + ["#k"]` 装 `<fflag:#root:名.`+元素路径+`>`（如 `name.qs.#0.a.#k`；`move_check` 的 `field_flags` 解析按 `.` 拆段 → `["qs","#0","a","#k"]` 既有支持）。
- **识别**（`dyn_elem_index`）：基投影允许 `Field`（名）、`Deref`（`*`）、**`Index{const_index:Some(i)}`（`#i`）**；末投影 `Index{const_index:None}`；base 命中 `dynamic_elem_bases` → `(root, idx, base)`。`p.qs[0].a[i]` 投影 `[Field qs, Index Some 0, Field a, Index None]` → `["qs","#0","a"]`；`p.m[0][j]` `[Field m, Index Some 0, Index None]` → `["m","#0"]`；`m[0][j]` `[Index Some 0, Index None]` → `["#0"]`；`p.arr[0][j]` `[Field arr, Deref, Index Some 0, Index None]` → `["arr","*","#0"]`。
- **动态 move**：清 `P+["#k"]` 实际元素 flag + 静态 moved `P+["#*"]`（如 `["qs","#0","a","#*"]`、`["m","#0","#*"]`、`["#0","#*"]`）。
- **动态赋值**：`emit_dyn_guarded_old_drop` 沿 base 构造投影：`*` → `Deref{ty:inner}`；`#i` → 建 uszie 临时局部（`Assign const i`）+ `Index{elem, stride, index: temp, const_index: Some(i)}`（`array_elem_place` 同形；随后按 `if idx == k` 链）；字段 → `Field{name,ty,offset}`；末端 + 动态 `Index{const_index:None}` → `Drop`；随后赋值 + `mark_place_initialized` 只置实际元素 flag；`unmark_place` 保留 moved；`same_place` 动态禁用。
- **释放**（复用 R9/R11/R12/R14 递归守卫）：候选含 `["qs","#0","a","#k"]`/`["m","#0","#k"]`/`["#0","#k"]`；`emit_guarded_field_drops` 递归：Struct 字段 → Array 臂按 `#i` 逐元素（`array_elem_place`）→ 嵌套 Array 再递归 → 元素候选 `switch flag_k → drop(place)`；**兄弟行/兄弟字段**（`p.qs[1].a[0]`、`p.qs[0].k`、`p.k`、`p.m[1][0]`）路径不与通配相交 → 正常可使用/析构；整行 `p.qs[0].a`、整 `p.qs`、整根 `p` 后读保守拒绝；Box 内嵌套数组 Box 臂 + 元素守卫 + `Free`。
- **move_check**：`place_key` R17 起动态 Index 追加 `#*`；`paths_overlap` 通配（`#*` 与 `#i` 相交；`#i` 精确匹配）；`p.qs[0].a[i]` → `["qs","#0","a","#*"]`；读 `p.qs[0].a[0]`/整 `a`/整行/整根 → 相交 → `E-USE-AFTER-MOVE`；`p.qs[1].a[0]`=`["qs","#1","a","#0"]` 不相交 → 允许；`p.qs[0].k`=`["qs","#0","k"]`、`p.k`=`["k"]` 允许；`m[0][j]`=`["#0","#*"]`；`m[1][0]`=`["#1","#0"]` 允许；`m[0][0]` 相交 → 拒绝；Drop 动态 `#*` 只验不标 + 等长通配祖先豁免；`FlagGuard` 零改动。

## 3. 行为（探针 + 测试；两路 `--run` exit 0）
| 形态 | 结果 |
|---|---|
| `let x = p.qs[0].a[i]; return p.k + p.qs[0].k + p.qs[1].k`（i=0/1） | run 0（24；兄弟行/兄弟字段可用；其余元素守卫析构） |
| `if c { let x = p.qs[1].a[i] }; return p.k+p.qs[0].k+p.qs[1].k`（c=false/true） | run 0（24；c=false 全 flag true → 全部元素守卫析构） |
| `p.qs[0].a[i] = new; string_len(p.qs[0].a[0])+string_len(p.qs[0].a[1])+p.qs[0].k`（i=0/1） | run 0（12；旧值守卫→赋值→只置实际元素） |
| 动态 move 后覆盖 `let x = p.qs[0].a[i]; p.qs[0].a[j] = new`（i=1,j=1；i=2,j=2）；`return p.qs[1].k` | run 0（8；不双 free） |
| 根嵌套数组 `let m: [[String;2];2]; let x = m[0][j]`（j=0/1） | run 0（0） |
| 字段嵌套数组 `p.m[0][j]`，再读 `p.m[1][0]`，`return p.k` | run 0（9；兄弟行可读） |
| 嵌套数组赋值 `m[1][j] = new; string_len(m[1][0])+string_len(m[1][1])`（j=0/1） | run 0（5） |
| Box 内嵌套数组 `p.arr[0][j]`（`arr: Box<[[String;2];2]>`）+ `p.k` | run 0（9；`["arr","*","#0"]`） |
| 兄弟行读 `let x = p.qs[0].a[i]; let y = p.qs[1].a[0]; return p.k` | 允许、run 0（9） |
| 动态 move 后读同元素 `p.qs[0].a[0]` / 整 `p.qs[0].a` / 整行 `p.qs` / 同嵌套子数组 `m[0][0]` | `E-USE-AFTER-MOVE`（通配 overlap；保守） |
| 外层动态 `let x = m[i][j]` 后读 `m[1][0]`（未进 flags） | `E-USE-AFTER-MOVE`（整根保守；边界） |

## 4. 测试（`array_elem_flags.rs` 8→10；测试 1684→1686；bins 127）
- **`const_chain_and_nested_array_dynamic_index`**：`A{a:[String;2],k}`、`P{qs:[A;2],k}`、`A3/P3`（3 元素覆盖）、`M{m:[[String;2];2],k}`、`B{arr:Box<[[String;2];2]>,k}`；`chain_move(p: P, i)`、`chain_cond(c,i)`、`chain_assign(i)`、`chain_assign_after_move(i,j)`、`nested_root(j)`、`nested_field(j)`、`nested_assign(j)`、`box_nested(j)`、`sibling_row(i)`；主函数 18 路断言 + `--run` exit 0；MIR：`= const false` ≥8、`switch copy _` ≥40。
- **`const_chain_and_nested_array_boundaries`**：5 负例——读同元素 / 整 `p.qs[0].a` / 整行 `p.qs` / 同嵌套子数组 `m[0][0]` / 外层动态 `m[i][j]` 后读 `m[1][0]` → 均 `E-USE-AFTER-MOVE`。
- `array_elem_flags.rs` 头注释更新（R20 常量下标链/嵌套数组静态外维支持；外层动态仍边界）。
- **回归**（R20 改动后）：`array_init` 2、`checks` 383/1 ignored、`box_field_move` 6、`box_heap` 5、`init_flow` 10、`field_moves` 3、`move_borrow`、`nll` 2、`enum_drop` 3、`partial_init` 2、`tuple_syntax` 6、`tuple_struct` 2、`for_borrow`、`real_bench` 5、`closure_owned_capture` 3、`ref_container_borrow` 2、`hashmap` 5、`target32_*`、`user_addr_limit_32` 3、`cli` 64、`fmt` 7、`test_cmd` 26、`dap` 107 全过；`l-frontend`/`l-types`/`l-hir`/`l-mir`/`l-borrow`/`l-codegen-llvm` 全过。
- `evidence-counts -Update`：bins **127**、tests **1690**、ignored 6、cargo-passed **1684**、门预期 **1686** = manifest ✓。

## 5. 性能/H3（B2-R20 后）
`scripts\stress-h3.ps1 -Scale 1.0`（2026-12-21 07:4x）：10k-fn 2.35s/182.7MB；10k-fields 0.27s/4.7MB；**100k-lines 2.58s/250.5MB**（预算 10s/2048MB）；200-deep 0.28s exit1；many-blocks-4k 0.86s/56.9MB；test 6.40s；**H3 STRESS PASSED**（硬预算下）；H3 用例无常量下标链/嵌套数组动态下标；100k 行 R19 2.17→2.58s（本轮机器负载偏高，预算内；R20 只加常量下标链基路径/投影构造）；readall 40k 不受影响（R7 边界 ~14.9s）。

## 6. precheck、门、提交（回填）
- 测试数：1684 → **1686**（+2）；诊断码 **102**；内建名 **32 行**；文法 69/95/17。
- precheck（2026-12-21 07:48:05–07:53:16，≈310.4s；开跑 HEAD `244cf8a`（B2-R19 收口；修复 AI 窗口 423–462 已收尾；D91 门中只读/待命）+R20）：musl 0、crates 0、lanc 定向 0（67 行/**1001** passed/0 failed/1 ignored：`array_elem_flags` **10**、`checks` 383/1 ignored、`box_field_move` 6、`init_flow` 10、`tuple_syntax` 6 等；未含 conformance 15）、**clippy 0**、fmt 0、evidence-counts 0 → 一次通过，无修复。
- **官方门尝试 1 通过（2026-12-21 07:53:16–08:04:24，≈668.7s；开跑 HEAD `244cf8a`（B2-R19 收口；树含 R20 未提交改动；D91 门中修复 AI 只读/待命 → 窗内无提交）**：**exit 0 / 1686 passed / 0 failed / 6 ignored / 144 行 / 668.7s / `QUALITY GATE PASSED` / 门后孤儿 0**；fmt 0、clippy 0、Linux musl 过；QEMU boot smoke + H1 fuzz；`array_elem_flags` 10、`array_init` 2、`checks` 383/1 ignored、`box_field_move` 6、`box_heap` 5、`init_flow` 10、`tuple_syntax` 6、`tuple_struct` 2、`for_borrow`、`conformance` 15（完整）、`grammar_contract` 5、`real_bench` 5、`nll` 2、`cli` 64、`dap` 107 等；`evidence counts` 门内 `EVIDENCE COUNTS OK`。**P-51**：窗内无提交（`244cf8a..HEAD` 空）→ 无需 P-51 复跑（门即稳定树）；**最终 1686 = 门 1686 + 0**（R19 1684 + `array_elem_flags` +2）。**D91 实测**：precheck 1 次 + 门 1 次；无修复、无门重试/无并发 flake；门 668.7s；一次通过；conformance 完整。
- **P-51**：窗内无提交 → 无需 P-51 复跑（门即稳定树；R20 改动在门快照工作树内）；见上。
- 最终：**1686 = 门 1686 + 0**；**提交**：**`20dcbf1`**（`lower.rs` + `array_elem_flags.rs` 8→10 + `evidence-counts.json`、R20 证据、P-99、21 §332、22 GAP-03、17 GL-04a、三环 + 状态提交）；CI：R19 `244cf8a` ci success（`f32d832` 无 runs）；**R20 `20dcbf1` 推送后 pending（恢复后回填）**；**门后孤儿 0**；**暂停：B2-R20 收口后按用户指示暂停，B2-R21 待恢复**。

## 7. 边界（如实）与后续（含暂停说明）
- **仍边界/保守**：**外层动态** `m[i][j]`/`p.qs[i].a[j]`/`p.m[i][j]`（base 是动态下标 → `field_chain_path` 返回 None → 不进 flags；整根保守：可能泄漏、不双 free；之后读整根/其他行 → `E-USE-AFTER-MOVE`（`#*` 通配））；动态+动态两层；嵌套数组元素作实参 `take(m[0][j])`/返回（应与根数组一致复用 R16 路径，未单独测）；`p.qs[0].a[i].s`/`p.arr[0][j].s` 字段移动回退整根（可能泄漏不双 free）；`&mut` 借用写回、Vec/HashMap、const fn 未测；只读动态下标也装 flags（MIR 增大 O(N)）；运行期分配计数未做；动态 move 后同元素/整子树读保守拒绝；循环内动态 move、自赋值/互赋后读保守 `E-USE-AFTER-MOVE`；未初始化根/R4 整根条件消费根不在此；未测：`while` 条件含 `p.qs[0].a[i]` 读、`for k in 0..N { p.qs[0].a[k] = ... }`、多常量链同根、常量下标链 + Box 根（`b.qs[0].a[i]`）、`p.m[0][j]` 的 Box 层在中间（`p.x.m[0][j]`）；未做形式化 move/borrow 等价。
- **暂停**：用户 2026-12-21 约 08:1x 指示「本轮结束后先暂停」→ **B2-R20 收口（提交/推送/清理/状态回填）后暂停，不自动进入 B2-R21**；恢复后从 B2-R21 继续（候选见 HANDOFF/交接/台账）。
- 仍缺（D90 全部 1.0 必做）：GAP-03 余项（外层动态 `m[i][j]`/嵌套多层动态、FnMut/FnOnce、`*r` 引用 T、自定义迭代器、OQ-U-07/08/09/线程锁 SMP）；GAP-07 `validate`/EFAULT/页表/CR3/32 位 hosted-内核堆/`cap_revoke_all(domain)`/TOCTOU/DMA；GAP-25 余项（夜间 `-Hours 8` 实跑、Linux 宿主原生全量、多机/RSS、parser 形式等价、liveness worklist/readall 40k 14.9s、`entry_alloca`）；GAP-19/GL-04f 余项（`if let`/`while let`/`let ... else`/元组·结构体模式 match/模式糖/`fmt` 折行）；GL-11c 余项；GL-11a/b/d/f–k；GL-08/09/10；手册/dogfood/契约；COMMON-01。
- **GAP-03 仍 🟡（根数组/字段数组/Box 链/静态常量链与嵌套数组静态外维已做；外层动态、FnMut 等余项仍在）；GAP-07/25/30 仍 🟡；GAP-19/GL-04f 仍 🟡；Gate-L 未过、无发布**；诊断码 **102**；测试 **1686**；文法 69/95/17。
