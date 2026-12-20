# GAP-03（P0）Box 内数组动态下标——`p.arr[i]`（`arr: Box<[T;N]>`，基路径含 `*` 段 `["arr","*"]`）、`Box<Box<[T;N]>>`、Box 根数组 `b[i]`、Box 根结构体字段 `b.a[i]`、`Box<Inner>` 字段数组 `p.inner.a[i]`：动态 move 运行时清 `["arr","*","#k"]` 元素 flag + 静态通配 `["arr","*","#*"]`；释放按元素守卫 + Box `Free`（不泄漏、不双 free）；**兄弟字段 `p.k`/`b.k`/`p.inner.z` 仍可用**；`p.arr[i] = new` 按 flag 守卫旧值并只置实际元素；`array_elem_flags.rs` 6→8；测试 1682→1684；H3 仍过

> 台账：**B2** `docs/l9.5/mainline-40-rounds-2026-12-20-b2.md` R18（用户 2026-12-20 约 21:5x：清除旧批次待发送自动目标、重开 40 轮 B2 R1–R40、每轮结束自动下一轮）；起点 HEAD `6f318d3`（B2-R17 收口）。
> 性质：**GAP-03（P0）动态下标元素级扩展**（R16 根数组 → R17 字段数组 → R18 Box 链路径；`crates\l-mir\src\lower.rs` + `crates\l-borrow\src\move_check.rs` 仅 `place_key` 通配已就位，lower 扩基路径）→ 按 D91：**precheck + 全量门 + 完整 conformance**。
> 诊断码仍 **102**（零新码）；内建名仍 **32 行**；**测试 1682 → 1684（+2：`array_elem_flags.rs` 6→8）**；文法仍 69/95/17。

## 1. 背景（R14/R17 边界 → R18）

- R14 已支持多级 Box 自动解引用与 Box 内数组/元组字段，但 **Box 内数组动态下标** `p.arr[i]`（`arr: Box<[T;N]>`）仍是 R14 边界：`move_key` 遇动态 Index 退化整根（字段 arr → `*` → 动态 Index → root []）→ 整根 `p` moved → **`p.arr` 其余元素泄漏**，且 R17 后 `p.k` 虽按路径允许（`["arr","*","#*"]` 不与 `["k"]` 相交），但释放走 `root_moved` → **整根跳过**（泄漏）；`if c { let x = p.arr[i] }` c=false 整根泄漏。
- R17 的基路径只收纯字段名链（`walk_field_chain` 遇 Box 返回 None）；Box 根数组 `b[i]`、Box 根结构体字段 `b.a[i]`、`Box<Inner>` 字段数组 `p.inner.a[i]`、`Box<Box<[T;N]>>` 同。
- R18：把基路径推广到**含 `*` 段的字段/Box 链**（与 `move_key`/`place_key` 同形）；常量下标链 `p.qs[0].a[i]`、嵌套数组元素 `p.m[i][j]`、`p.a[i].s` 字段移动仍边界。

## 2. 设计（B2-R18）——Box 感知的基路径

- **基路径解析**（`dyn_base_mir_path`，替代 R17 `dyn_base_path`）：`field_chain_path(base)` → (root, HIR 路径；含 `#i` 跳过)；沿 `root_ty` 走 HIR 路径：
  - 每段前**剥离 Box 链**（`while Box(inner) { mir.push("*"); ty = inner }`；Ref → None）；
  - 字段段必须 Struct 字段（push 字段名，`ty = 字段类型`）；
  - 路径走完后**再剥离 Box 链**（Index 自动解引用：`p.arr[i]` 的 base `p.arr` 类型 `Box<[T;N]>` → push `*` → 内层 `[T;N]`）；
  - 末类型须 owned `Array{elem,len}`（elem needs_drop、len>0）→ 基路径 = `mir`。
  - 例：根数组 `a[i]`→`[]`；字段数组 `p.a[i]`→`["a"]`；`p.q.a[i]`→`["q","a"]`；**`p.arr[i]`→`["arr","*"]`**；**`p.arr[i]`（`Box<Box<[T;2]>>`）→`["arr","*","*"]`**；**Box 根数组 `b[i]`→`["*"]`**；**Box 根结构体字段 `b.a[i]`→`["*","a"]`**；**`Box<Inner>` 字段数组 `p.inner.a[i]`→`["inner","*","a"]`**。
- **`walk_field_chain`**：`*` 段 → 要求当前类型 `Box(inner)`，记 `("*", inner)`；其余同 R17（纯字段段、`#i` → None）。
- **安装**（`install_dynamic_elem_bases`，R17 起不变）：对每个基路径 P，数组 `N` 元素路径 `P + ["#k"]` 装 `<fflag:#mir根:名.`+元素路径+`>`（初值 true）；并入 `field_flag_roots`（缺失才装）；`dynamic_elem_bases` 记基路径。Box 路径 flag 名含 `*` 段（R10/R14 既有 `<fflag>` 解析支持：`name.arr.*.#0` → 路径 `["arr","*","#0"]`）。
- **识别**（`dyn_elem_index`）：基投影允许 `Field`（→ 字段名）与 **`Deref`（→ `*`）**；末投影 `Index{const_index:None}`；base 命中 `dynamic_elem_bases` → `(root, idx, base)`。`p.arr[i]` 的 MIR 投影 `[Field arr, Deref, Index]` → `["arr","*"]`；Box 根 `b[i]` `[Deref, Index]` → `["*"]`。
- **动态 move**：运行时清 `["arr","*","#k"]` 实际元素 flag + 静态 moved `["arr","*","#*"]`（通配）。
- **动态赋值**：`emit_dyn_guarded_old_drop` 沿 base 构造投影：`*` → `Deref{ty: inner}`（Box 链）；字段 → `Field{name,ty,offset}`；末端 + `Index{const_index:None}` → `Drop` 动态地点；随后赋值 + 只置实际元素 flag；`unmark_place` 保留 moved；`same_place` 动态禁用。
- **释放**（复用 R9/R11/R14 Box 守卫机制）：候选含 `["arr","*","#k"]`；`emit_guarded_field_drops`：
  - `Field arr` rel `["arr"]`（祖先候选 `["arr"]` 来自 R11 `note_field_cf`，或直接递归）→ Box 臂：`*` 子节点 rel `["arr","*"]` → 元素 `["arr","*","#k"]` → `switch flag_k → drop(p.arr.*[#k])`（`[#k]` 元素 Drop）→ Box `Free`（`free(p.arr)`；`Box<Box<[T;2]>>` 内/外两层 Free）；
  - **兄弟字段 `p.k` / `b.k` / `p.inner.z` 正常析构**；整数组 `let y = p.arr`（moved `["arr"]`）→ 子树跳过（Box 由 y 析构）；`p.arr = box_new([...])` 整数组赋值走 R9 字段覆盖分支（目标 `["arr"]`）+ 全置元素 flag；
  - 未 move 元素 flag=true 析构、已 move 元素 false 跳过、x 正常析构 → **不泄漏、不双 free**（c=false 全 flag true → 全部元素析构 + Free）。
- **move_check**：`place_key` R17 起动态 Index 一律追加 `#*` → `p.arr[i]` = `["arr","*","#*"]`；`paths_overlap` 通配 → 读 `p.arr[0]`/整数组 `p.arr`/整根 `p`/再次 `p.arr[j]` 相交 → `E-USE-AFTER-MOVE`；`p.k`=`["k"]`、`p.inner.z`=`["inner","*","z"]` 不相交 → **允许**；Drop 动态 `#*`（含 `["arr","*","#*"]`）只验不标 + 等长通配祖先豁免（`is_dyn_drop`）；`FlagGuard` 零改动（`<fflag>` 路径含 `*` 段已由 R10/R14 支持）。

## 3. 行为（探针 + 测试；两路 `--run` exit 0）
| 形态 | 结果 |
|---|---|
| `let x = p.arr[i]; return p.k`（i=0/1） | run 0（9；兄弟字段可用；其余元素守卫析构 + Box Free） |
| `if c { let x = p.arr[i] }; return p.k` c=false/true | run 0（9；c=false 全 flag true → 全部元素析构 + Free、不泄漏） |
| `mut p; p.arr[i] = new; string_len(p.arr[0])+string_len(p.arr[1])+p.k` | run 0（14；旧值守卫→赋值→只置实际元素→后续读可用） |
| 动态 move 后覆盖 `let x = p.arr[i]; p.arr[j] = new`（i/j 四组含同下标） | run 0（9；不双 free；通配保留 → 之后读数组保守拒绝） |
| `Box<Box<[String;2]>>` `p.arr[i]` + `p.k` | run 0（9；基路径 `["arr","*","*"]`、两层 Free） |
| Box 根数组 `b: Box<[String;2]>`：`let x = b[i]` | run 0（2；基路径 `["*"]`） |
| Box 根结构体 `b: Box<R>`：`let x = b.a[i]; return b.k` | run 0（9；基路径 `["*","a"]`） |
| `Box<Inner>` 字段数组 `p.inner.a[i]; return p.k + p.inner.z` | run 0（13；基路径 `["inner","*","a"]`） |
| 动态 move 后读 `p.arr[0]` / 整数组 `let y = p.arr` / 整根 `let y = p` / 再次 `p.arr[j]` | `E-USE-AFTER-MOVE`（`["arr","*","#*"]` 通配 overlap；保守） |
| 自赋值 `p.arr[i]=p.arr[i]` / 互赋 `p.arr[j]=p.arr[i]` 后读 | `E-USE-AFTER-MOVE`（动态地点不做同地点判定、通配保留；保守边界） |
| R14 旧边界 `if c { let x = p.arr[i] }`（`box_field_move` `dyn_boundary`） | 仍两路 run 0；现走元素 flag（泄漏已修；用例保留做回归） |

## 4. 测试（`array_elem_flags.rs` 6→8；测试 1682→1684；bins 127）
- **`box_array_dynamic_index_and_siblings`**：`P { arr: Box<[String;2]>, k }`、`P3 { arr: Box<[String;3]>, k }`、`P2 { arr: Box<Box<[String;2]>>, k }`、`R { a: [String;2], k }`、`Inner { a: [String;2], z }`、`W { inner: Box<Inner>, k }`；`move_sibling(p: P, i)`、`cond_sibling(c,i)`、`assign_field(i)`、`assign_after_move(i,j)`、`deep(i)`、`root_array(i)`、`root_struct(i)`、`inner_field(i)`；主函数 19 路断言 + `--run` exit 0；MIR：`= const false` ≥6、`free(` ≥4、`switch copy _` ≥30。
- **`box_array_dynamic_index_boundaries`**：6 负例——动态 move 后读同数组元素 / 整数组移出后读 / 整根 `p` 移出 / 再次动态 move / 自赋值 / 互赋后读 → 均 `E-USE-AFTER-MOVE`。
- `box_field_move.rs` R14 动态边界注释/断言文案更新（R18 起走元素 flag；用例保留）；`array_elem_flags.rs` 头注释更新（R18 Box 链支持；常量下标链/嵌套数组/循环/自赋值仍边界）。
- **回归**（R18 改动后）：`array_init` 2、`checks` 383/1 ignored、`box_field_move` 6、`box_heap` 5、`init_flow` 10、`field_moves` 3、`move_borrow`、`nll` 2、`enum_drop` 3、`partial_init` 2、`tuple_syntax` 6、`tuple_struct` 2、`for_borrow`、`real_bench` 5、`closure_owned_capture` 3、`ref_container_borrow` 2、`hashmap` 5、`target32_*`、`user_addr_limit_32` 3、`cli` 64、`fmt` 7、`test_cmd` 26、`dap` 107 全过；`l-frontend`/`l-types`/`l-hir`/`l-mir`/`l-borrow`/`l-codegen-llvm` 全过。
- `evidence-counts -Update`：bins **127**、tests **1688**、ignored 6、cargo-passed **1682**、门预期 **1684** = manifest ✓。

## 5. 性能/H3（B2-R18 后）
`scripts\stress-h3.ps1 -Scale 1.0`（2026-12-21 07:0x）：10k-fn 1.99s/179.5MB；10k-fields 0.24s/4.7MB；**100k-lines 2.18s/250.4MB**（预算 10s/2048MB）；200-deep 0.24s exit1；many-blocks-4k 0.72s/57.8MB；test 5.42s；**H3 STRESS PASSED**（硬预算下）；H3 用例无 Box 内数组动态下标；100k 行 2.18→2.18s（噪声内）；readall 40k 不受影响（R7 边界 ~14.9s）。

## 6. precheck、门、提交（回填）
- 测试数：1682 → **1684**（+2）；诊断码 **102**；内建名 **32 行**；文法 69/95/17。
- precheck（2026-12-21 07:05:01–07:09:38，≈277.7s；开跑 HEAD `6f318d3`（B2-R17 收口；修复 AI 窗口 423–462 已收尾；D91 门中只读/待命）+R18）：musl 0、crates 0、lanc 定向 0（67 行/**999** passed/0 failed/1 ignored：`array_elem_flags` **8**、`checks` 383/1 ignored、`box_field_move` 6、`init_flow` 10、`tuple_syntax` 6 等；未含 conformance 15）、**clippy 0**、fmt 0、evidence-counts 0 → 一次通过，无修复。
- **官方门尝试 1 通过（2026-12-21 07:09:38–07:19:54，≈616.1s；开跑 HEAD `6f318d3`（B2-R17 收口；树含 R18 未提交改动；D91 门中修复 AI 只读/待命 → 窗内无提交）**：**exit 0 / 1684 passed / 0 failed / 6 ignored / 144 行 / 616.1s / `QUALITY GATE PASSED` / 门后孤儿 0**；fmt 0、clippy 0、Linux musl 过；QEMU boot smoke + H1 fuzz；`array_elem_flags` 8、`array_init` 2、`checks` 383/1 ignored、`box_field_move` 6、`box_heap` 5、`init_flow` 10、`tuple_syntax` 6、`tuple_struct` 2、`for_borrow`、`conformance` 15（完整）、`grammar_contract` 5、`real_bench` 5、`nll` 2、`cli` 64、`dap` 107 等；`evidence counts` 门内 `EVIDENCE COUNTS OK`。**P-51**：窗内无提交（`6f318d3..HEAD` 空）→ 无需 P-51 复跑（门即稳定树）；**最终 1684 = 门 1684 + 0**（R17 1682 + `array_elem_flags` +2）。**D91 实测**：precheck 1 次 + 门 1 次；无修复、无门重试/无并发 flake；门 616.1s；一次通过；conformance 完整。
- **P-51**：窗内无提交 → 无需 P-51 复跑（门即稳定树；R18 改动在门快照工作树内）；见上。
- 最终：**1684 = 门 1684 + 0**；**提交**：**`c697856`**（`lower.rs` + `array_elem_flags.rs` 6→8 + `box_field_move.rs` 注释/文案 + `box_field_move.rs`；`evidence-counts.json`、R18 证据、P-97、21 §330、22 GAP-03、17 GL-04a、三环 + 状态提交）；CI：R17 `6f318d3` ci+release success（`efc6043` 无 runs）；**R18 `c697856` 推送后 pending（B2-R19 回填）**；**门后孤儿 0**。

## 7. 边界（如实）与后续
- **仍边界/保守**：常量下标链后的动态下标 `p.qs[0].a[i]`（HIR 路径含 `#i` 直接跳过）；嵌套数组元素 `p.m[i][j]`（基路径 `p.m` 元素类型是数组，外层动态 Index 的基类型是 `[T;N]` 数组本身？`p.m[i]` 为动态下标、`p.m[i][j]` 第二层基是动态 Index → `field_chain_path` 对动态 Index 返回 None → 跳过）；`p.a[i].s`/`p.arr[i].s` 字段移动回退整根（可能泄漏不双 free）；`&mut p.arr[i]`/借用写回、Vec/HashMap、const fn 动态下标未测；只读动态下标也装 flags（MIR 增大 O(N)）；运行期分配计数未做（证据=MIR flag 链/守卫/Free+两路 run+覆盖组合）；动态 move 后 `p.arr` 及其元素读/整根 move 保守拒绝；循环内动态 move、自赋值/互赋后读保守 `E-USE-AFTER-MOVE`；未初始化根/R4 整根条件消费根不在此；未测：`while` 条件含 `p.arr[i]` 读、`for k in 0..N { p.arr[k] = ... }`、字段数组元素作实参 `take(p.arr[i])`/`return p.arr[i]`、多字段/多 Box 数组同根（多基路径 flags 并存）、`Box<Inner>` 多级（`Box<Box<Inner>>` 字段数组 `["*","*","a"]`）、字段数组+整根条件 move 组合；未做形式化 move/borrow 等价。
- 仍缺（D90 全部 1.0 必做）：GAP-03 余项（常量下标链 `p.qs[0].a[i]`、嵌套数组动态下标 `p.m[i][j]`、FnMut/FnOnce、`*r` 引用 T、自定义迭代器、OQ-U-07/08/09/线程锁 SMP）；GAP-07 `validate`/EFAULT/页表/CR3/32 位 hosted-内核堆/`cap_revoke_all(domain)`/TOCTOU/DMA；GAP-25 H3 连续夜间/Linux 宿主原生全量/多机 RSS/parser 形式等价/liveness worklist（readall 40k 14.9s）；GAP-19/GL-04f 余项（`if let`/`while let`/`let ... else`/元组·结构体模式 match/模式糖/`fmt` 折行）；GL-11c 余项；GL-11a/b/d/f–k；GL-08/09/10；手册/dogfood/契约；COMMON-01。
- **GAP-03 仍 🟡（根数组 + 字段数组 + Box 链动态下标已做；常量下标链/嵌套数组、FnMut 等余项仍在）；GAP-07/25/30 仍 🟡；GAP-19/GL-04f 仍 🟡；Gate-L 未过、无发布**；诊断码 **102**；测试 **1684**；文法 69/95/17。
