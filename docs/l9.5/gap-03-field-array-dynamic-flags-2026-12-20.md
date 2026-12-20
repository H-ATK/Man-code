# GAP-03（P0）字段数组动态下标——`p.a[i]`/`q.p.a[i]` 元素级运行时 drop 标志：动态 move 运行时清 `["a","#k"]` 元素 flag + 静态通配 `["a","#*"]`；释放按元素守卫（其余元素照常析构）；**兄弟字段 `p.k`/`q.z`/`q.p.k` 在动态 move 后仍可用**；`p.a[i] = new` 按 flag 守卫旧值并只置实际元素；整数组 `let y = p.a` 整根移走正常；`array_elem_flags.rs` 4→6；测试 1680→1682；H3 仍过

> 台账：**B2** `docs/l9.5/mainline-40-rounds-2026-12-20-b2.md` R17（用户 2026-12-20 约 21:5x：清除旧批次待发送自动目标、重开 40 轮 B2 R1–R40、每轮结束自动下一轮）；起点 HEAD `5039af0`（B2-R16 收口）。
> 性质：**GAP-03（P0）动态下标元素级扩展**（R16 根数组 → R17 结构体字段数组；`crates\l-mir\src\lower.rs` + `crates\l-borrow\src\move_check.rs`）→ 按 D91：**precheck + 全量门 + 完整 conformance**。
> 诊断码仍 **102**（零新码；复用 `E-USE-AFTER-MOVE`/`E-DOUBLE-DROP` 等）；内建名仍 **32 行**；**测试 1680 → 1682（+2：`array_elem_flags.rs` 4→6）**；文法仍 69/95/17。

## 1. 背景（R16 边界 → R17）

- R16 已把**根数组**动态下标 `a[i]` 做成元素级 `<fflag>`；但**结构体字段数组** `p.a[i]`（`struct P { a: [String; N], k: i64 }`）仍整根保守：
  - `let x = p.a[i]` 在 `move_key`/`place_key` 退化整根 → 整根 `p` 标 moved → **`p.a` 其余元素泄漏**，且**兄弟字段 `p.k` 也 `E-USE-AFTER-MOVE`**；
  - `if c { let x = p.a[i] }` c=false 时连 `p.k` 不可用；`p.a[i] = new` 与动态 move 组合错；
  - 嵌套 `q.p.a[i]` 同。
- R17：把 R16 的「基路径」从 `[]`（根数组）推广到**纯字段名链**（`["a"]`/`["p","a"]`）；Box 内数组（`p.arr[i]`，`arr: Box<[T;N]>`）、常量下标链（`q.qs[0].a[i]`）、嵌套数组元素、未初始化根/整根条件消费根仍边界。

## 2. 设计（B2-R17）——基路径 + 字段前缀投影

- **检测**（`dynamic_elem_bases`；替代 R16 `dynamic_elem_roots`）：候选中 HIR 根=已初始化 owned 根（参数/`let x = ...`）；任意位置出现动态下标 `Index { base, index 非 Int }`：
  - `field_chain_path(base)` 得 (root, HIR 路径)；路径含 `#i`（常量下标链）跳过；
  - 路径为空 → 根数组：根类型须 `Array{elem,len}`（`elem` needs_drop、`len>0`）→ 基路径 `[]`；
  - 路径非空 → `walk_field_chain(types, root_ty, hpath)`：**逐段必须是 Struct 字段**（遇 Box/`*`/常量下标/Ref → None）→ 末类型须 owned `Array` → 基路径=纯字段名链；
  - 记录 `root → [基路径...]`（去重）。
  - 过滤（`lower_body`）：跳过 R4 整根条件消费根（`flag_candidates`）与 R12 未初始化根全叶（`leaf_flag_candidates`）。
- **安装**（`install_dynamic_elem_bases`）：Let 有初值 / 参数处，对每个基路径 P：数组 `N` 个元素路径 `P + ["#k"]` 装 `<fflag:#mir根:名.`+元素路径+`>`（初值 true）；并入 `field_flag_roots`（缺失才装）；记 `dynamic_elem_roots`（MIR 根）与 `dynamic_elem_bases`（根 → 基路径列表）。
- **识别**（`dyn_elem_index(p)` → `(root, idx, base)`）：地点投影 = `[Field*] + [Index{const_index:None}]`（无 Deref/常量 Index/Slice）；收集前缀字段名 `base`；根在 `dynamic_elem_bases` 且 `base` 已登记 → 命中。根数组 `base=[]`，字段数组 `base=["a"]`/`["p","a"]`，统一处理。
- **动态 move**（`mark_place_moved`）：`emit_dyn_flag_update(root, idx, false, base)`（`for k: if i==k flag_k=false`，k 遍历 `base+["#k"]` 连续存在者）；静态 moved 记 **`base + ["#*"]`**（根数组 `["#*"]`；字段数组 `["a","#*"]`/`["p","a","#*"]`）。
- **动态赋值**（`drop_old_for_assign`）：`emit_dyn_guarded_old_drop(root, idx, base)`：按 base 构造 `Field{name,ty,offset}` 前缀投影 + `Index{const_index:None}` 动态地点；`for k: if i==k { switch flag_k { true → drop(p.a[i]) } }`；随后赋值 + `mark_place_initialized` → `emit_dyn_flag_update(..., true, base)` 只置实际元素；`unmark_place` 保留 moved；`same_place` 动态地点禁用。
- **释放**（复用 R9/R11 机制）：`field_flag_roots` 候选含 `["a","#k"]`/`["p","a","#k"]`；`emit_guarded_field_drops` 递归到字段数组元素 → `switch flag_k → drop(p.a[#k])`；**兄弟字段 `p.k`/`q.z`/`q.p.k` 正常析构**；整数组 `let y = p.a`（moved `["a"]`）→ 字段 `a` 子树跳过，兄弟照常；`p.a = [new...]` 整数组赋值走 R9 字段覆盖分支（`emit_guarded_field_drops` 目标 `["a"]`）+ 全置元素 flag；未 move 元素 flag=true 析构、已 move 元素 false 跳过、x 正常析构 → 不泄漏、不双 free。
- **move_check**（`crates/l-borrow/src/move_check.rs`，仅此文件）：`place_key` 动态 Index 一律追加 `#*`（此前 `fields` 非空会退化根）→ `p.a[i]` → `["a","#*"]`；`paths_overlap` 通配（R16 已有）→ 读 `p.a[0]`/整数组 `p.a`/整根 `p`/再次 `p.a[j]` 均与 `["a","#*"]` 相交 → `E-USE-AFTER-MOVE`；`p.k` 路径 `["k"]` 不相交 → **允许**；`unmark_place` 含 `#*` 不清；`Drop` 动态 `#*`（含 `["a","#*"]`）只验不标且等长通配不算祖先（`is_dyn_drop`）→ `p.a[i] = new` 旧值守卫合法且不污染后续读；`FlagGuard` 零改动。Box 内数组 `p.arr[i]` → `["arr","*","#*"]`（无元素 flag；整根保守边界不变；`p.k` 现按 moved 路径判定为允许，但释放仍整根跳过——泄漏边界）。

## 3. 行为（探针 + 测试；两路 `--run` exit 0）
| 形态 | 结果 |
|---|---|
| `let x = p.a[i]; return p.k`（i=0/1） | run 0（**p.k 可用**；其余元素作用域末守卫析构） |
| `if c { let x = p.a[i] }; return p.k`（c=false/true） | run 0（c=false 全 flag true → 全部元素守卫析构；p.k 正常） |
| `mut p; p.a[i] = new; string_len(p.a[0])+string_len(p.a[1])+p.k` | run 0（14；旧值守卫→赋值→只置实际元素→后续读可用） |
| 动态 move 后覆盖 `let x = p.a[i]; p.a[j] = new`（i/j 四组含同下标） | run 0（9；不双 free；通配保留 → 之后读数组保守拒绝） |
| 嵌套 `q.p.a[i]`；`return q.z + q.p.k` | run 0（13；两级字段数组 + 兄弟字段） |
| 参数根 `fn move_sibling(p: P, i)`：`let x = p.a[i]; return p.k` | run 0（9；参数根装元素 flag） |
| 整数组移出 `let y = p.a; return p.k` | run 0（9；整数组 move 正常、兄弟可用） |
| Copy 字段数组 `p.a: [i64;2]` 动态读 | 不装 flag（elem 非 owned），行为不变 |
| 动态 move 后读 `p.a[0]` / 整数组 `let y = p.a` / 整根 `let y = p` / 再次 `p.a[j]` 动态 move | `E-USE-AFTER-MOVE`（`["a","#*"]` 通配 overlap；保守） |
| 自赋值 `p.a[i]=p.a[i]` / 互赋 `p.a[j]=p.a[i]` 后读 | `E-USE-AFTER-MOVE`（动态地点不做同地点判定、通配保留；保守边界） |
| Box 内数组 `p.arr[i]`（`arr: Box<[String;2]>`） | 仍无元素 flag：`if c { let x = p.arr[i] }` 两路 run 0；`p.k` 现可用（place_key 通配），但释放整根跳过（泄漏边界） |

## 4. 测试（`array_elem_flags.rs` 4→6；测试 1680→1682；bins 127）
- **`field_array_dynamic_index_and_siblings`**：`struct P { a: [String;2], k: i64 }`、`P3 { a: [String;3], k }`、`Q { p: P, z }`；`move_sibling(p: P, i)`、`cond_sibling(c,i)`、`assign_field(i)`、`assign_after_move(i,j)`、`nested(i)`、`whole_field_then_sibling()`；主函数 14 路断言 + `--run` exit 0；MIR：`= const false` ≥4、`switch copy _` ≥20。
- **`field_array_dynamic_index_boundaries`**：6 负例——动态 move 后读同数组元素 / 整数组移出后读元素 / 整根 `p` 移出 / 再次动态 move / 自赋值 / 互赋后读 → 均 `E-USE-AFTER-MOVE`。
- R16 旧负例 `n7_field_array`（`p.a[i]` → E-USE-AFTER-MOVE）删除并转正（R16 边界 → R17 支持）；`array_elem_flags.rs` 头/测试注释更新（字段数组 `p.a[i]`/`p.q.a[i]` 自 R17 起支持；Box/常量下标链/循环/自赋值仍边界）。
- **回归**（R17 改动后）：`array_init` 2、`checks` 383/1 ignored、`box_field_move` 6（含 R14 Box 数组动态边界：`p.arr[i]` 两路 run 0 仍过）、`box_heap` 5、`init_flow` 10、`field_moves` 3、`move_borrow`、`nll` 2、`enum_drop` 3、`partial_init` 2、`tuple_syntax` 6、`tuple_struct` 2、`for_borrow`、`real_bench` 5、`closure_owned_capture` 3、`ref_container_borrow` 2、`hashmap` 5、`target32_*`、`user_addr_limit_32` 3、`cli` 64、`fmt` 7、`test_cmd` 26、`dap` 107 全过；`l-frontend`/`l-types`/`l-hir`/`l-mir`/`l-borrow`/`l-codegen-llvm` 全过。
- `evidence-counts -Update`：bins **127**、tests **1686**、ignored 6、cargo-passed **1680**、门预期 **1682** = manifest ✓。

## 5. 性能/H3（B2-R17 后）
`scripts\stress-h3.ps1 -Scale 1.0`（2026-12-21 06:4x）：10k-fn 1.97s/181.6MB；10k-fields 0.24s/4.7MB；**100k-lines 2.18s/250.9MB**（预算 10s/2048MB）；200-deep 0.24s exit1；many-blocks-4k 0.72s/58.8MB；test 5.41s；**H3 STRESS PASSED**（硬预算下）；H3 用例无字段数组动态下标；100k 行 R16 2.16→2.18s（噪声内）；readall 40k 不受影响（R7 边界 ~14.9s）。

## 6. precheck、门、提交（回填）
- 测试数：1680 → **1682**（+2）；诊断码 **102**；内建名 **32 行**；文法 69/95/17。
- precheck 1（2026-12-21 06:35:33–06:40:15，≈281.7s；开跑 HEAD `5039af0`（B2-R16 收口；修复 AI 窗口 423–462 已收尾；D91 门中只读/待命）+R17）：musl 0、crates 0、lanc 定向 0（67 行/**997** passed/0 failed/1 ignored：`array_elem_flags` **6**、`checks` 383/1 ignored、`box_field_move` 6、`init_flow` 10、`tuple_syntax` 6 等；未含 conformance 15）、fmt 0、evidence-counts 0 → **clippy 101**（`lower.rs:3003/3085` `casting to the same type is unnecessary (u64 -> u64)`：R17 把 `for k in 0..n` 改为 `k: u64` 循环后 `value: k as u64` 冗余）→ 改 `value: k` + fmt + `cargo clippy -p l-mir -p l-borrow -p lanc --all-targets -- -D warnings` **0**；**precheck 2**（06:40:30–06:43:52，≈202.3s；紧凑重跑）：musl 0、`l-borrow`+`l-mir` 0、lanc 定向（`array_elem_flags`/`array_init`/`checks`/`box_field_move`/`init_flow`/`field_moves`/`move_borrow`）0、**clippy 0**、fmt 0、evidence-counts 0 → **17 行 / 471 passed / 0 failed / 1 ignored**。
- **官方门尝试 1 通过（precheck 2 后；2026-12-21 06:43:52–06:55:25，≈693.6s；开跑 HEAD `5039af0`（B2-R16 收口；树含 R17 未提交改动；D91 门中修复 AI 只读/待命 → 窗内无提交）**：**exit 0 / 1682 passed / 0 failed / 6 ignored / 144 行 / 693.5s / `QUALITY GATE PASSED` / 门后孤儿 0**；fmt 0、clippy 0、Linux musl 过；QEMU boot smoke + H1 fuzz；`array_elem_flags` 6、`array_init` 2、`checks` 383/1 ignored、`box_field_move` 6（R14 Box 数组动态边界仍过）、`box_heap` 5、`init_flow` 10、`tuple_syntax` 6、`tuple_struct` 2、`for_borrow`、`conformance` 15（完整）、`grammar_contract` 5、`real_bench` 5、`nll` 2、`cli` 64、`dap` 107 等；`evidence counts` 门内 `EVIDENCE COUNTS OK`。**P-51**：窗内无提交（`5039af0..HEAD` 空）→ 无需 P-51 复跑（门即稳定树）；**最终 1682 = 门 1682 + 0**（R16 1680 + `array_elem_flags` +2）。**D91 实测**：precheck 2 次（clippy 101 → 修复 → 0）+ 门 1 次；无门重试/无并发 flake；门 693.6s；一次通过；conformance 完整。
- **P-51**：窗内无提交 → 无需 P-51 复跑（门即稳定树；R17 改动在门快照工作树内）；见上。
- 最终：**1682 = 门 1682 + 0**；**提交**：**`efc6043`**（`lower.rs` + `move_check.rs` + `array_elem_flags.rs` 4→6 + `evidence-counts.json`、R17 证据、P-96、21 §329、22 GAP-03、17 GL-04a、三环 + 状态提交）；CI：R16 `5039af0` ci+release success（`70a1157` 无 runs）；**R17 `efc6043` 推送后 pending（B2-R18 回填）**；**门后孤儿 0**。

## 7. 边界（如实）与后续
- **仍边界/保守**：Box 内数组 `p.arr[i]`（`arr: Box<[T;N]>`）无元素 flag（整根保守；`p.k` 允许但释放整根跳过→泄漏边界）；常量下标链后动态下标 `q.qs[0].a[i]`、嵌套数组元素 `p.m[i][j]`、`p.a[i].s` 字段移动回退整根（可能泄漏不双 free）；未初始化根（R12 全叶）与整根条件消费根（R4）不在此；循环内动态 move、自赋值 `p.a[i]=p.a[i]`/互赋 `p.a[j]=p.a[i]` 后读保守 `E-USE-AFTER-MOVE`；动态 move 后 `p.a` 及其元素读/整根 move 保守拒绝（与 R16 一致）；`&mut p.a[i]`/借用写回、Vec/HashMap、const fn 动态下标未测；只读动态下标也装 flags（MIR 增大 O(N)）；运行期分配计数未做（证据=MIR flag 链/守卫+两路 run+覆盖组合）；未做形式化 move/borrow 等价。
- **未测**：`while` 条件含 `p.a[i]` 读；`for k in 0..N { p.a[k] = ... }` 常量循环；字段数组元素作为用户函数实参 `take(p.a[i])`/`return p.a[i]`（应与根数组一致复用 R16 路径，未单独测）；多字段数组同根（`struct P { a: [String;2], b: [String;2] }`，两基路径 flags 并存）未单独测；字段数组 + 整根条件 move 组合（R4 跳过）边界。
- 仍缺（D90 全部 1.0 必做）：GAP-03 余项（Box 内动态下标、FnMut/FnOnce、`*r` 引用 T、自定义迭代器、OQ-U-07/08/09/线程锁 SMP）；GAP-07 `validate`/EFAULT/页表/CR3/32 位 hosted-内核堆/`cap_revoke_all(domain)`/TOCTOU/DMA；GAP-25 H3 连续夜间/Linux 宿主原生全量/多机 RSS/parser 形式等价/liveness worklist（readall 40k 14.9s）；GAP-19/GL-04f 余项（`if let`/`while let`/`let ... else`/元组·结构体模式 match/模式糖/`fmt` 折行）；GL-11c 余项；GL-11a/b/d/f–k；GL-08/09/10；手册/dogfood/契约；COMMON-01。
- **GAP-03 仍 🟡（根数组 + 字段数组动态下标已做；Box 内/常量下标链、FnMut 等余项仍在）；GAP-07/25/30 仍 🟡；GAP-19/GL-04f 仍 🟡；Gate-L 未过、无发布**；诊断码 **102**；测试 **1682**；文法 69/95/17。
