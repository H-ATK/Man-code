# GAP-03（P0）任意动态维 + 动态间/尾静态段——`DynShape` 推广为 `prefix + (Dyn + mids[i])*`：3D 动态单元 `m[i][j][k]`、2D 动态单元 + 尾字段 `p.a[i][j].s`、2D 动态单元整值 `p.a[i][j]`/`m[i][j]`、整行/整面 `p.a[i]`/`m[i]`、Box 3D `p.arr[i][j][k]`；动态 move 清实际命中叶子；静态通配 `prefix + (#* + mids[i])*`；兄弟字段 `p.k`/`p.a[1][0].n` 允许；`m[i][j][k]` 后读任一行/面/单元保守 `E-USE-AFTER-MOVE`；`array_elem_flags.rs` 12→14；测试 1690→1692；H3 仍过

> 台账：**B2** `docs/l9.5/mainline-40-rounds-2026-12-20-b2.md` R23；起点 HEAD `dae22d2`（B2-R22 收口；R22 CI `ffc453e` ci+release success、`dae22d2` ci success 已回填）。
> 性质：**GAP-03（P0）动态下标形状推广**（R16 根数组 → R17 字段数组 → R18 Box 链 → R20 静态常量下标链 → R21 动态外层/行/子数组/2D 动态单元 → R23 **任意动态维 + 动态间/尾静态段**；`crates\l-mir\src\lower.rs`；`move_check` 零改动）→ 按 D91：**precheck + 全量门 + 完整 conformance**（P0 lowering 轮）。
> 诊断码仍 **102**（零新码）；内建名仍 **32 行**；**测试 1690 → 1692（+2：`array_elem_flags.rs` 12→14）**；bins 仍 128；文法仍 69/95/17。

## 1. 背景（R21 边界 → R23）

- R21 的 `DynShape` 只支持「静态前缀 + 动态维 +（1D：尾静态；2D：间静态 + 第二动态维）」，固定最多 2 个动态维、且 2D 后不能有尾静态。
- 仍边界（实测现状）：
  - `let x = m[i][j][k]`（3D 动态单元，`m: [[[String;2];2];2]`）：形状只有 2 维 → `classify_chain` 拒绝 → 不进 flags → 整根保守、**整数组泄漏**；
  - `let x = p.a[i][j].s`（2D 动态单元 + 尾字段，`C{s,n}`）：尾静态不在形状内 → 不进 flags → 整根保守/泄漏；
  - `let c = p.a[i][j]`（2D 动态单元整值，单元为 `C` 聚合）→ 同上；
  - `m[i][j]` 整内行、`m[i]` 整面、`p.arr[i][j][k]`（Box 3D）等同理。
- R23：把 `DynShape` 推广为**任意 ≥1 动态维**：`prefix`（静态前缀）+ 每个动态维后接静态段 `mids[i]`（`i<dims-1` = 间静态；最后 = 尾静态，可为空）；叶子 = `prefix + (#o_i + mids[i])* + lp`；`lens[i]` = 每个动态维数组长度。R16–R21 的全部形态都是该模型的特例（1D 单元 `a[i]`：`dims=1, mids=[[]]`；`m[i]`：`mids=[[]]`、`suffixes=[#0,#1]`；`p.qs[i].a`：`mids=[[a]]`；2D `m[i][j]`：`mids=[[],[]]`）。

## 2. 设计（B2-R23）——通用 `DynShape`

- **形状**：`DynShape { prefix, mids: Vec<Vec<String>>, lens: Vec<u64>, suffixes }`；`dims = lens.len()`；`leaf(idxs, lp) = prefix + (#o_i + mids[i])* + lp`；`leaves()` 递归枚举全部 `lens` 组合 × 叶后缀；`wildcards()` = `prefix + (#* + mids[i])*`：
  - `m[i][j][k]` → prefix []、mids [[],[],[]]、lens [2,2,2]、suffixes [[]]；叶子 `#o #p #q`；通配 `#* #* #*`；
  - `p.a[i][j].s` → prefix [`a`]、mids [[], [`s`]]、lens [2,2]、suffixes [[]]；叶子 `a #o #p s`；通配 `a #* #* s`；
  - `p.a[i][j]`（整单元 `C`）→ prefix [`a`]、mids [[],[]]、suffixes [`s`]（`n` Copy 不装）；叶子 `a #o #p s`；通配 `a #* #*`；
  - `p.a[i]`（整行 `[C;2]`）→ prefix [`a`]、mids [[]]、suffixes [`#0 s`,`#1 s`]；叶子 `a #o #k s`；通配 `a #*`；
  - `m[i]`（整面 `[[String;2];2]`）→ prefix []、mids [[]]、suffixes [`#0 #0`,`#0 #1`,`#1 #0`,`#1 #1`]；通配 `#*`；
  - `m[i][j]`（整内行 `[String;2]`）→ prefix []、mids [[],[]]、suffixes [`#0`,`#1`]；叶子 `#o #p #k`；通配 `#* #*`；
  - `p.arr[i][j][k]`（Box 3D）→ prefix [`arr`,`*`]、mids [[],[],[]]、lens [2,2,2]；通配 `arr * #* #* #*`。
- **检测** `classify_chain`：地地点链 `place_chain`（字段/常量 `#i`/动态 `Dyn`）→ 取全部动态位置；要求链形态为「静态前缀 +（Dyn + 静态段）*」；`mids[i]` = 第 i 个动态维之后的静态段（末段到链尾）。类型走查：`walk_static_tokens(prefix)` → 每维 `strip_box_mir`（Box 链归入前一段：首维归 `prefix`，否则并入上一维 `mids[i-1]`）→ 数组（len>0）→ 走该维之后的静态段 `mids[i]` → 末值类型 `owned_leaf_paths`（空则跳过）。失败（动态维处非数组、`Ref`、零长、值内含 Box/Ref、Copy 值）→ None（边界）。
- **匹配** `dyn_match`：投影 → `(is_dyn, seg)`；形状串联 `prefix + Dyn + mids[0] + Dyn + mids[1] + … + Dyn + mids[d-1]` 完全匹配；动态索引局部按出现顺序进入 `idxs`。
- **动态 move** `emit_dyn_set(..., false)`：递归 `for o in 0..lens[dim]: if idxs[dim]==o { … }`；最内层对每个叶后缀清 `flag[leaf(fixed, lp)] = false`；静态 moved 通配 `wildcards()`（`m[i][j][k]` → `#* #* #*`；`p.a[i][j].s` → `a #* #* s`；整单元 → `a #* #*`；整行 → `a #*`）。
- **动态赋值** `emit_dyn_guard_old`：同样递归嵌套；最内层 `switch flag → true: drop(叶子动态地点)`；`build_dyn_leaf_place` 按 `prefix + (Dyn(idxs[i]) + mids[i])* + lp` 构造投影（动态维用实际索引局部；`lp` 内 `#k`/字段常量）→ `place_key` 含 `#*` → `is_dyn_drop` 只验不标 moved；赋值后 `emit_dyn_set(..., true)` 只置实际叶子；`unmark_place` 保留 moved；`same_place` 动态禁用。
- **释放**：复用 R9/R11/R12/R14 递归守卫（Struct/Tuple/Array `#i`/Box `*` 到叶子候选 → `switch flag → drop`）；候选=全部叶子；通配 `#*` 不触发祖先跳过；未 move 行/面/单元 flag=true 析构、已 move false 跳过、接收者正常析构 → 不泄漏、不双 free。
- **move_check 零改动**：`place_key` 动态 Index 全部追加 `#*`（`m[i][j][k]`=`["#*","#*","#*"]`、`p.a[i][j].s`=`["a","#*","#*","s"]`、`p.a[i][j]`=`["a","#*","#*"]`、`p.a[i]`=`["a","#*"]`、`m[i]`=`["#*"]`、`p.arr[i][j][k]`=`["arr","*","#*","#*","#*"]`）；`paths_overlap` 通配/`is_dyn_drop`/等长通配祖先豁免/`unmark_place`/`FlagGuard` 既有逻辑直接适用。

## 3. 行为（探针 + 测试；两路 `--run` exit 0）
| 形态 | 结果 |
|---|---|
| `let x = m[i][j][k]`（3D；i/j/k=0 / 1,1,1 / 0,1,0）；`string_len(x)` | run 0（2；其余 7 单元守卫析构；x 析构所持单元） |
| `m[i][j][k] = "zzz"`；三层循环 `0..2` 动态读 8 单元长度和 | run 0（17；旧值按 flag 守卫、只置实际单元；动态读未被通配阻塞） |
| `let x = p.a[i][j].s`；`len(x)+p.a[1][0].n+p.k`（i,j=0,0 / 1,1 / 0,1） | run 0（41；尾字段移出；兄弟 `n`/`p.k` 可读；cell(1,0).n 未被移走） |
| `let c = p.a[i][j]`（整单元 `C`）；`c.n+p.k` | run 0（19 / 49；整单元移出；`C` 的 `s` 由 c 析构；其余单元守卫析构） |
| `let r = p.a[i]`（整行 `[C;2]`）；`r[0].n+p.k` | run 0（19 / 39；整行移出；其余行守卫析构） |
| `let pl = m[i]`（整面 `[[String;2];2]`）；`len(pl[1][0])` | run 0（2；整面移出；其余面守卫析构） |
| `let r = m[i][j]`（整内行 `[String;2]`）；`len(r[0])` | run 0（2；内行移出；其余内行守卫析构） |
| `let x = p.arr[i][j][k]`（Box 3D）+ `p.k` | run 0（11；`["arr","*",#*,#*,#*]`；Box Free + 叶子守卫） |
| 3D move 后读 `m[1][1][1]` / `m[1][1]`（行）/ `m[1]`（面）/ `m[0][0]`（内行） | 均 `E-USE-AFTER-MOVE`（通配 `#* #* #*`） |
| 3D move 后再次动态 move `m[i][j][1-k]` | `E-USE-AFTER-MOVE`（通配覆盖 → 保守） |
| `p.a[i][j].s` move 后读 `p.a[1][0].s` / 整单元 `p.a[1][0]` | `E-USE-AFTER-MOVE`（`a #* #* s` 通配） |
| 整单元 `p.a[i][j]` move 后读 `p.a[1][0].n` | `E-USE-AFTER-MOVE`（`a #* #*` 通配；整单元被移走，Copy 字段也不可读） |
| 2D 静态尾：`m[i][0][0]`（动态外层 + 静态内层）后读 `m[1][1][1]` / `m[1][1]` | check 0（通配 `#* #0 #0` 精确：只移 (x,0,0)，(1,1,*) 不受影响；**更精确的保守**） |
| 兄弟字段 `p.k` / `p.a[1][0].n`（`p.a[i][j].s` move 后） | 允许（不与通配相交；正例覆盖） |

## 4. 测试（`array_elem_flags.rs` 12→14；测试 1690→1692；bins 128）
- **`deep_dynamic_dims_and_tail_fields`**：`C{s:String,n:i64}`、`P{a:[[C;2];2],k}`、`B{arr:Box<[[[String;2];2];2]>,k}`；`three_dim_move(i,j,k)`、`three_dim_assign(i,j,k)`（三层循环动态读 8 单元 = 17）、`cell_tail_field(i,j)`（41）、`cell_whole(i,j)`（19/49）、`row_whole(i)`（19/39）、`plane_whole(i)`（2）、`inner_row_whole(i,j)`（2）、`box_three_dim(i,j,k)`（11）；主函数 **18 路断言** + `--run` exit 0；MIR：`= const false` ≥30、`switch copy _` ≥120、`drop(` ≥40。
- **`deep_dynamic_dims_and_tail_boundaries`**：8 负例——`m[i][j][k]` 后读 `m[1][1][1]`/`m[1][1]`/`m[1]`/`m[0][0]`、二次动态 move `m[i][j][1-k]`；`p.a[i][j].s` 后读 `p.a[1][0].s`/整单元 `p.a[1][0]`；整单元 `p.a[i][j]` 后读 `p.a[1][0].n` → 均 `E-USE-AFTER-MOVE`。
- 头注释更新（R23 任意动态维/尾静态；边界：显式 `*r`、动态维处非数组/Ref、值内 Box/Ref、未初始化根、循环、自赋值/互赋、同一动态地点二次动态 move）。
- **回归**（见台账）：`array_elem_flags` 14、`const_strings` 2、`array_init` 2、`checks` 383/1 ignored、`box_field_move` 6、`box_heap` 5、`init_flow` 10、`field_moves` 3、`move_borrow`、`nll` 2、`enum_drop` 3、`partial_init` 2、`tuple_syntax` 6、`tuple_struct` 2、`for_borrow`、`real_bench` 5、`closure_owned_capture` 3、`ref_container_borrow` 2、`hashmap` 5、`target32_*`、`user_addr_limit_32` 3、`cli` 64、`fmt` 7、`test_cmd` 26、`dap` 107 全过；`l-frontend`/`l-types`/`l-hir`/`l-mir`/`l-borrow`/`l-codegen-llvm` 全过。
- `evidence-counts -Update`：bins **128**、tests **1696**、ignored 6、cargo-passed **1690**、门预期 **1692** = manifest ✓。

## 5. 性能/H3（B2-R23 后）
`scripts\stress-h3.ps1 -Scale 1.0`（2026-12-21 12:21）：10k-fn 2.27s/182.9MB；10k-fields 0.26s/4.7MB；**100k-lines 2.30s/251.6MB**（预算 10s/2048MB）；200-deep 0.25s exit1；many-blocks-4k 0.79s/65.8MB；test 5.93s；**H3 STRESS PASSED**（硬预算下）；H3 用例无多级动态下标（只影响动态下标形态检测/叶子守卫，不改热路径）；100k 行 R22 2.58→2.30s（噪声内）；readall 40k 不受影响（R7 边界 ~14.9s）。

## 6. precheck、门、提交（回填）
- 测试数：1690 → **1692**；诊断码 **102**；内建名 **32 行**；文法 69/95/17。
- precheck 尝试 2 通过（2026-12-21 12:28:56–12:34:33，≈337.4s；开跑 HEAD `dae22d2`（B2-R22 收口；修复 AI 窗口 423–462 已收尾；D91 门中只读/待命）+R23；R22 收口后暂停已执行、本轮为恢复后继续）：musl 0、crates 0、lanc 定向 0（68 行/**1007** passed/0 failed/1 ignored：`array_elem_flags` **14**、`const_strings` 2、`checks` 383/1 ignored、`box_field_move` 6、`init_flow` 10、`tuple_syntax` 6 等；未含 conformance 15）、**clippy 0**、fmt 0、evidence-counts 0；尝试 1（12:23:28–12:28:28，≈300.2s）clippy 101 needless_range_loop ×3（`DynShape::leaf`/`wildcards`/`build_dyn_leaf_place` 的 `for i in 0..dims { mids[i] }` → 改 `zip` 迭代）→ 修后复验 clippy 0（`cargo clippy -p l-mir -p lanc --all-targets -- -D warnings`）、fmt 0、`array_elem_flags` 14 过；重跑 precheck 2 一次通过，无测试失败。
- **官方门尝试 1 通过（稳定树；2026-12-21 12:34:33–12:46:12，≈699.0s；开跑 HEAD `dae22d2`（B2-R22 收口；树含 R23 未提交改动；D91 门中修复 AI 只读/待命 → 窗内无提交 `dae22d2..HEAD` 空）**：**exit 0 / 1692 passed / 0 failed / 6 ignored / 145 行 / 699.0s / `QUALITY GATE PASSED` / 门后孤儿 0**；fmt 0、clippy 0、Linux musl 过；QEMU boot smoke + H1 fuzz；`array_elem_flags` 14、`const_strings` 2、`array_init` 2、`checks` 383/1 ignored、`box_field_move` 6、`box_heap` 5、`init_flow` 10、`tuple_syntax` 6、`tuple_struct` 2、`for_borrow`、`conformance` 15（完整）、`grammar_contract` 5、`real_bench` 5、`nll` 2、`cli` 64、`dap` 107 等；`evidence counts` 门内 `EVIDENCE COUNTS OK`。**P-51**：窗内无提交（`dae22d2..HEAD` 空）→ 无需 P-51 重跑（门即稳定树）；**最终 1692 = 门 1692 + 0**（R22 1690 + `array_elem_flags` +2）。**D91 实测**：precheck 2 次（第 1 次 clippy 101 → 修 needless_range_loop；第 2 次通过）+ 门 1 次；无测试失败/flake；门 699.0s。
- **P-51**：窗内无提交（`dae22d2..HEAD` 空）→ 无需 P-51 重跑（门即稳定树）；见上。
- 最终：**1692 = 门 1692 + 0**；**提交**：**`d9bc7d5`**（`lower.rs` `DynShape` 推广 + `array_elem_flags.rs` 12→14 + `evidence-counts.json`、R23 证据、P-102、21 §335、22 GAP-03、17 GL-04a、三环 + 状态提交）；**门后孤儿 0**；**下一轮 B2-R24 自动开始**。

## 7. 边界（如实）与后续
- **仍边界/保守**：显式 `*r` 基（`(*r)[i]`）；动态维处非数组/`Ref`；被移值内含 Box/Ref（`owned_leaf_paths` 拒绝，如 `p.a[i][j].boxed` 为 `Box<String>`）；未初始化根/R4 整根条件消费根；循环内动态 move、自赋值/互赋、**同一动态地点二次动态 move**（通配覆盖 → 保守 `E-USE-AFTER-MOVE`）；动态 move 后读任一行/面/单元/整数组/同字段保守拒绝（兄弟字段 `p.k`/`p.a[1][0].n` 允许；动态外层+静态内层 `m[i][0][0]` 后读 `m[1][1][1]` 因通配 `#* #0 #0` 精确而允许）；整单元/整行/整面 move 后读其 Copy 字段保守拒绝（`p.a[1][0].n`）；`&mut` 借用写回、Vec/HashMap、const fn 未测；只读动态下标也装 flags（MIR 增大 O(∏ lens × 叶数)）；运行期分配计数未做；未测：`while` 条件含多级动态读、`for k in 0..N { m[i][j][k]=... }`（动态写后用 `for` 读已验证 3D）、多级元素作实参 `take(m[i][j][k])`/返回、4D+、`p.a[i][j].s.n`（`s` 内字段）、`m[i][j].f`（数组单元无字段）；未做形式化 move/borrow 等价。
- 仍缺（D90 全部 1.0 必做）：GAP-03 余项（FnMut/FnOnce、`*r` 引用 T/更广自别名、自定义迭代器、OQ-U-07/08/09/线程锁 SMP；动态下标已覆盖 1D–3D/任意维+尾静态）；GAP-28 余项（位域、const 泛型、`const fn` 长度位置、非零指针静态初值）；GAP-07 `validate`/EFAULT/页表/CR3/32 位 hosted-内核堆/`cap_revoke_all(domain)`/TOCTOU/DMA；GAP-25 余项（夜间 `-Hours 8` 实跑、Linux 宿主全量、多机/RSS、parser 形式等价、liveness worklist/readall 40k 14.9s、`entry_alloca`）；GAP-19/GL-04f 余项（`if let`/`while let`/`let ... else`/元组·结构体模式 match/模式糖/`fmt` 折行）；GL-11c 余项（HashMap 其他键值/`Entry`/`for`/`try_with_capacity`；`Box<Vec<T>>` 多级方法；std/async/TLS/threads）；GL-11a 余项；GL-08/09/10；手册/dogfood/契约；COMMON-01。
- **GAP-03 仍 🟡（本轮动态下标推广到任意动态维 + 尾静态；FnMut/FnOnce/`*r`/迭代器/SMP 等仍在）；GAP-28、GAP-07/25/30、GAP-19/GL-04f 仍 🟡；Gate-L 未过、无发布**；诊断码 **102**；测试 **1692**；文法 69/95/17。
