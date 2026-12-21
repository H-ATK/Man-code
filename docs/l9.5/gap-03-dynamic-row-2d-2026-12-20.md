# GAP-03（P0）动态外层/行/子数组/2D 动态单元——`m[i]`/`p.qs[i]`/`p.qs[i].a`/`p.arr[i]`/`m[i][j]`/`p.qs[i].a[j]`/`p.arr[i][j]`：统一「动态下标形状（`DynShape`）+ 叶子 `<fflag>` + 运行时索引链」——动态 move 清实际行/子数组/单元叶子；释放按叶子守卫（嵌套两维）；`m[i][j]=new`/`m[i]=row`/`p.qs[i]=A(..)`/`p.qs[i].a=[..]` 按 flag 守卫旧叶子并只置实际叶子；动态 move 后读任一行/列/单元/整数组保守 `E-USE-AFTER-MOVE`；兄弟字段 `p.k`/`p.qs[r].k` 仍可用；≥3 动态维/动态+静态+动态+静态仍边界；`array_elem_flags.rs` 10→12；测试 1686→1688；H3 仍过

> 台账：**B2** `docs/l9.5/mainline-40-rounds-2026-12-20-b2.md` R21（旧批次 R1–R22 已终止；B2 R1–R40；用户 2026-12-21 约 08:1x 暂停指示已在 R20 收口后执行，本轮为恢复后继续）；起点 HEAD `daa2548`（B2-R20 收口）。
> 性质：**GAP-03（P0）动态下标元素级统一**（R16 根数组 → R17 字段数组 → R18 Box 链 → R20 静态常量下标链 → R21 **动态外层/行/子数组/2D 动态单元**；`crates\l-mir\src\lower.rs` 重构为 `DynShape` 形状匹配；`move_check` 零改动）→ 按 D91：**precheck + 全量门 + 完整 conformance**（P0 轮）。
> 诊断码仍 **102**（零新码）；内建名仍 **32 行**；**测试 1686 → 1688（+2：`array_elem_flags.rs` 10→12）**；文法仍 69/95/17。

## 1. 背景（R20 边界 → R21）

- R16–R20 动态下标仅支持「静态基路径 + 最后一个动态维」的 1D 形态（`a[i]`/`p.a[i]`/`p.arr[i]`/`p.qs[0].a[i]` 等）。
- 仍边界（实测现状）：
  - `let x: [String;2] = m[i]`（嵌套数组整行动态移出）：R20 装行级 flag 能工作但语义窄；
  - `let x = p.qs[i].a`（动态行 + 静态字段数组子数组）：整根 `p` 退化 moved → **其余元素/行泄漏**、兄弟 `p.k` 仍可用但整 `p` 释放跳过；
  - `m[i][j]`、`p.qs[i].a[j]`、`p.arr[i][j]`（**动态外层 + 动态内层 2D 单元**）：不进 flags → 整根保守、**整数组泄漏**（不双 free）；
  - `m[i] = row`、`p.qs[i] = A(..)`、`p.qs[i].a = [..]` 等动态行/子数组覆盖同理；
  - 动态 move 后读任一行/单元：旧行为整根 moved → 一律拒绝（保守但过宽）。
- R21：把 R16–R20 的「基路径」推广为**动态下标形状**（1D 静态前缀+动态维+(可选尾静态)；2D 静态前缀+动态维+间静态+动态维），叶子 flag 落在被移动值/单元/行下的 **owned 叶**；运行时按实际索引清/置/守卫叶子；释放复用 R9/R11/R12/R14 递归守卫。

## 2. 设计（B2-R21）——`DynShape` 统一形状

- **形状 `DynShape`**：`prefix`（静态前缀 MIR 段：字段/`*`(Box)/`#i`(常量下标)）+ 动态维 +（1D：`mid`=尾静态；2D：`mid`=两动态维间的静态 + 第二个动态维）；`outer_len`/`inner_len`；`suffixes`=被移动值/单元类型下的 owned 叶路径（`owned_leaf_paths`）。**叶子** = `prefix + #o + mid +（2D：#k）+ lp`：
  - `a[i]` → prefix []、suffixes [[]]（叶子 `#o`）；`p.a[i]` → prefix [`a`]；`p.arr[i]` → prefix [`arr`,`*`]；`p.qs[0].a[i]` → prefix [`qs`,`#0`,`a`]；
  - `m[i]` → prefix []、suffixes [`#0`,`#1`]（叶子 `#o #k` = 所有单元）；
  - `p.qs[i]` → prefix [`qs`]、suffixes [`a #0`,`a #1`]（叶子 `qs #o a #k`）；
  - `p.qs[i].a` → prefix [`qs`]、mid [`a`]、suffixes [`#0`,`#1`]（叶子 `qs #o a #k`）；
  - `m[i][j]` → prefix []、mid []、second、suffixes [[]]（叶子 `#o #k`）；
  - `p.qs[i].a[j]` → prefix [`qs`]、mid [`a`]、second、suffixes [[]]；
  - `p.arr[i][j]` → prefix [`arr`,`*`]、mid []、second。
- **检测** `dynamic_shapes`：对每个地点形态表达式（Local/Field/Index 链；显式 `*r` 等 → None）求链 `place_chain`（字段/常量 `#i`/动态 `Dyn`）→ `classify_chain`：0 动态维忽略；1 动态维且末段 → 1D；1 动态维 + 尾静态 → 行/子数组；2 动态维且第二维在末 → 2D；≥3 维、动态后接动态再静态、非数组基、Copy 元素/值 → None（边界）。候选根=已初始化 owned 根（参数/`let init Some`）；`lower_body` 过滤 R4 `flag_candidates` / R12 `leaf_flag_candidates`。
- **安装** `install_dynamic_shapes`：所有形状叶子去重 → `<fflag:#mir根:名.叶子路径>`（初值 true；并入 `field_flag_roots`）；`dynamic_shapes` 记 MIR 根 → 形状列表。
- **匹配** `dyn_match(p)`：地点投影 → `(is_dyn, seg)` 序列（`Field`→名；`Deref`→`*`；`Index{Some}`→`#i`；`Index{None}`→Dyn+索引局部）；与已登记形状按 `prefix/mid/second` 完全匹配 → `(root, shape, idxs)`。
- **动态 move**：`emit_dyn_set(root, shape, idxs, false)`：
  - 1D：`for o: if i==o { for lp: flag[prefix+#o+mid+lp] = false }`（行/子数组覆盖清该行全部叶子；单元叶子清单个）；
  - 2D：`for o: if i==o { for k: if j==k { for lp: flag[prefix+#o+mid+#k+lp] = false } }`；
  - 静态 moved 通配：`prefix + #* + mid [+ #*]`（行/子数组/单元维；保守：之后读任一行/列/单元/整数组都拒绝；兄弟字段 `p.k`/`p.qs[r].k` 不与通配相交 → 允许）。
- **动态赋值**：`emit_dyn_guard_old` 旧叶子守卫——对实际 `(o[,k])` 的叶子：`switch flag → true: drop(叶子动态地点)`；叶子 Drop 地点用**动态下标**构造（`prefix + Dyn(idxs[0]) + mid + [Dyn(idxs[1])] + lp`，`lp` 内 `#k` 常量）→ `place_key` 含 `#*` → move_check `is_dyn_drop` 只验不标 moved（旧值析构后紧随赋值，不污染后续读）；随后赋值 + `emit_dyn_set(..., true)` 只置实际叶子；`unmark_place` 保留 moved；`same_place` 动态地点禁用。
- **释放**（复用 R9/R11/R12/R14 递归守卫）：候选=全部叶子；`emit_guarded_field_drops` 递归 Struct/Tuple/Array（按 `#i`）/Box（`*` 子节点+Free）到叶子候选 → `switch flag → drop(叶子常量地点)`；兄弟字段正常；整根/整行被移走时通配不触发祖先跳过（`#*` 字面段不与具体 `#i` 前缀匹配）；未 move 行/单元 flag=true 析构、已 move false 跳过、x/接收者正常析构 → 不泄漏、不双 free。
- **move_check**：`place_key` R17 起动态 Index 追加 `#*`（`m[i]`=`["#*"]`、`m[i][j]`=`["#*","#*"]`、`p.qs[i].a`=`["qs","#*","a"]`、`p.qs[i]`=`["qs","#*"]`、`p.arr[i][j]`=`["arr","*","#*","#*"]`）；`paths_overlap` 通配（`#*` 与 `#i` 相交；`#i` 精确匹配）；`is_dyn_drop`/`Drop` 等长通配祖先豁免与 `unmark_place` 保留通配、`FlagGuard` 均零改动。

## 3. 行为（探针 + 测试；两路 `--run` exit 0）
| 形态 | 结果 |
|---|---|
| `let x: [String;2] = m[i]`（i=0/1）；`x[0]` | run 0（行移出；其余行析构；x 析构所持行） |
| `let x: A = p.qs[i]; x.k + p.k`（i=0/1） | run 0（16/17；行移出；`p.k` 可用） |
| `let x: [String;2] = p.qs[i].a`；`p.k+p.qs[0].k+p.qs[1].k` | run 0（24；子数组移出；其余行/字段析构） |
| `let x: [String;2] = p.arr[i]`（Box 行）+ `p.k` | run 0（9；`["arr","*","#*"]`；Box Free） |
| `let x = m[i][j]`（i=0,j=1 / i=1,j=0） | run 0（2D 动态单元移出；其余单元析构） |
| `let x = p.qs[i].a[j]; return p.k` | run 0（9；行内字段数组动态单元） |
| `m[i][j] = new` 后读 4 单元长度和 | run 0（9；旧值按 flag 守卫、只置实际单元） |
| `m[i][j] = new` 两次覆盖 | run 0（10；不双 free） |
| `m[i] = [new,new]`（i=0/1）；读 `m[0][0]+m[1][0]` | run 0（5；行覆盖按 flag 守卫旧行全部叶子） |
| `p.qs[i] = A([zz,yy],5)`；`n = len(qs[0].a[0])+len(qs[1].a[0])+p.qs[i].k+p.k` | run 0（18） |
| `p.qs[i].a = [zzz,yyy]`；`n = len(qs[0].a[0])+len(qs[1].a[0])+p.k` | run 0（14；子数组覆盖） |
| 动态 move 后读同/他行/单元：`m[i]`→`m[1][0]`；`p.qs[i]`→`p.qs[1].k`/`p.qs[i].k`；`p.qs[i].a`→`p.qs[1].a[0]`/`p.qs[i]`；`m[i][j]`→`m[1][0]`/`m[0][0]`；`p.qs[i].a[j]`→`p.qs[0].a[0]` | 均 `E-USE-AFTER-MOVE`（通配 overlap；保守） |
| 兄弟字段 `p.k`/`p.qs[0].k`/`p.qs[1].k`（`p.qs[i].a`/`m[i]` 等 move 后） | 允许（不与通配相交；正例覆盖） |

## 4. 测试（`array_elem_flags.rs` 10→12；测试 1686→1688；bins 127）
- **`dynamic_row_subarray_and_2d_cells`**：`A{a:[String;2],k}`、`P{qs:[A;2],k}`、`B{arr:Box<[[String;2];2]>,k}`；`row_nested(i)`、`row_struct(i)`、`row_subarr(i)`、`row_box(i)`、`cell_2d(i,j)`、`cell_struct(i,j)`、`cell_assign(i,j)`、`cell_assign_twice(i,j)`、`row_assign_nested(i)`、`row_assign_struct(i)`、`subarr_assign(i)`；主函数 **22 路断言** + `--run` exit 0；MIR：`= const false` ≥12、`switch copy _` ≥60。
- **`dynamic_row_subarray_and_2d_boundaries`**：8 负例（`m[i]`→`m[1][0]`；`p.qs[i]`→`p.qs[1].k`/`p.qs[i].k`；`p.qs[i].a`→`p.qs[1].a[0]`/整行 `p.qs[i]`；`m[i][j]`→`m[1][0]`/`m[0][0]`；`p.qs[i].a[j]`→`p.qs[0].a[0]`）→ 均 `E-USE-AFTER-MOVE`。
- 头注释更新（R21 动态外层/行/子数组/2D 支持；≥3 动态维、动态+静态+动态+静态、显式 `*r`、未初始化根、循环、自赋值/互赋仍边界）。
- **回归**（R21 改动后）：`array_init` 2、`checks` 383/1 ignored、`box_field_move` 6、`box_heap` 5、`init_flow` 10、`field_moves` 3、`move_borrow`、`nll` 2、`enum_drop` 3、`partial_init` 2、`tuple_syntax` 6、`tuple_struct` 2、`for_borrow`、`real_bench` 5、`closure_owned_capture` 3、`ref_container_borrow` 2、`hashmap` 5、`target32_*`、`user_addr_limit_32` 3、`cli` 64、`fmt` 7、`test_cmd` 26、`dap` 107 全过；`l-frontend`/`l-types`/`l-hir`/`l-mir`/`l-borrow`/`l-codegen-llvm` 全过。
- `evidence-counts -Update`：bins **127**、tests **1692**、ignored 6、cargo-passed **1686**、门预期 **1688** = manifest ✓。

## 5. 性能/H3（B2-R21 后）
`scripts\stress-h3.ps1 -Scale 1.0`（2026-12-21 10:0x）：10k-fn 2.05s/181.8MB；10k-fields 0.27s/4.7MB；**100k-lines 2.25s/251.3MB**（预算 10s/2048MB）；200-deep 0.27s exit1；many-blocks-4k 0.83s/50.5MB；test 5.74s；**H3 STRESS PASSED**（硬预算下）；H3 用例无动态外层/2D 动态；100k 行 R20 2.58→2.25s（噪声内）；readall 40k 不受影响（R7 边界 ~14.9s）。

## 6. precheck、门、提交（回填）
- 测试数：1686 → **1688**（+2）；诊断码 **102**；内建名 **32 行**；文法 69/95/17。
- precheck（2026-12-21 08:19:34–08:24:43，≈308.8s；开跑 HEAD `daa2548`（B2-R20 收口；R20 收口后暂停已执行；恢复后继续 B2-R21；修复 AI 窗口 423–462 已收尾；D91 门中只读/待命））：musl 0、crates 0、lanc 定向 0（67 行/**1003** passed/0 failed/1 ignored：`array_elem_flags` **12**、`checks` 383/1 ignored、`box_field_move` 6、`init_flow` 10、`tuple_syntax` 6 等；未含 conformance 15）、**clippy 0**、fmt 0、evidence-counts 0 → 一次通过，无修复。
- **官方门尝试 1 通过（2026-12-21 08:24:43–08:43:35，≈1131.7s；开跑 HEAD `daa2548`（B2-R20 收口；树含 R21 未提交改动；D91 门中修复 AI 只读/待命 → 窗内无提交）**：**exit 0 / 1688 passed / 0 failed / 6 ignored / 144 行 / 1131.7s / `QUALITY GATE PASSED` / 门后孤儿 0**；fmt 0、clippy 0、Linux musl 过；QEMU boot smoke + H1 fuzz；`array_elem_flags` 12、`array_init` 2、`checks` 383/1 ignored、`box_field_move` 6、`box_heap` 5、`init_flow` 10、`tuple_syntax` 6、`tuple_struct` 2、`for_borrow`、`conformance` 15（完整）、`grammar_contract` 5、`real_bench` 5、`nll` 2、`cli` 64、`dap` 107 等；`evidence counts` 门内 `EVIDENCE COUNTS OK`。**P-51**：窗内无提交（`daa2548..HEAD` 空）→ 无需 P-51 复跑（门即稳定树）；**最终 1688 = 门 1688 + 0**（R20 1686 + `array_elem_flags` +2）。**D91 实测**：precheck 1 次 + 门 1 次；无修复、无门重试/无并发 flake；门 1131.7s（本轮门耗时偏长 ~19min，机器负载/编译缓存冷；仍一次通过）；conformance 完整。
- **P-51**：窗内无提交 → 无需 P-51 复跑（门即稳定树；R21 改动在门快照工作树内）；见上。
- 最终：**1688 = 门 1688 + 0**；**提交**：**`87e4347`**（`lower.rs` 重构为 `DynShape` + `array_elem_flags.rs` 10→12 + `evidence-counts.json`、R21 证据、P-100、21 §333、22 GAP-03、17 GL-04a、三环 + 状态提交）；CI：R20 `daa2548` ci+release success（`20dcbf1` 无 runs）；**R21 `87e4347` 推送后 pending（B2-R22 回填）**；**门后孤儿 0**。

## 7. 边界（如实）与后续
- **仍边界/保守**：**≥3 动态维**（`m[i][j][k]`）、**动态后接动态再静态**链（`m[i][j].f`/`p.qs[i].a[j].k` 等尾静态未纳入 2D）、**动态行内再动态+静态尾**（`p.qs[i].a[j].x` 已由 2D 单元覆盖单元格本身；更深的 `.x` 尾不在形状内）、显式 `*r` 基（`(*r)[i]`）、未初始化根/R4 整根条件消费根、循环内动态 move、自赋值/互赋后读（保守 `E-USE-AFTER-MOVE`）；动态 move 后**读任一行/列/单元/整数组**保守拒绝（比精确行级更保守；兄弟字段 `p.k`/`p.qs[r].k` 允许）；行/子数组覆盖后通配保留 → 后续读该行/数组保守拒绝（其他未 move 路径同）；`&mut` 借用写回、Vec/HashMap、const fn 未测；只读动态下标也装 flags（MIR 增大 O(N)/O(N²) 行-单元）；运行期分配计数未做；未测：`while` 条件含动态行/单元读、`for k in 0..N { m[i][k]=... }`、动态行/单元元素作实参 `take(m[i][j])`/返回、多形状同根混合、`Box` 内 2D 行/单元（`p.arr[i][j]` 已支持叶子 `["arr","*","#o","#k"]`；`p.arr[i]` 行已测；`p.arr[i][j]` 未单独测）；未做形式化 move/borrow 等价。
- 仍缺（D90 全部 1.0 必做）：GAP-03 余项（≥3 动态维、动态+静态+动态+静态尾、FnMut/FnOnce、`*r` 引用 T、自定义迭代器、OQ-U-07/08/09/线程锁 SMP）；GAP-07 `validate`/EFAULT/页表/CR3/32 位 hosted-内核堆/`cap_revoke_all(domain)`/TOCTOU/DMA；GAP-25 余项（夜间 `-Hours 8` 实跑、Linux 宿主原生全量、多机/RSS、parser 形式等价、liveness worklist/readall 40k 14.9s、`entry_alloca`）；GAP-19/GL-04f 余项（`if let`/`while let`/`let ... else`/元组·结构体模式 match/模式糖/`fmt` 折行）；GL-11c 余项；GL-11a/b/d/f–k；GL-08/09/10；手册/dogfood/契约；COMMON-01。
- **GAP-03 仍 🟡（R16–R21 动态下标 1D 单元/行/子数组/静态常量链/Box 链/2D 动态单元已做；≥3 维、FnMut 等余项仍在）；GAP-07/25/30 仍 🟡；GAP-19/GL-04f 仍 🟡；Gate-L 未过、无发布**；诊断码 **102**；测试 **1688**；文法 69/95/17。
