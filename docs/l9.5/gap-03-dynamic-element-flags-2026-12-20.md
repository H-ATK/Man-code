# GAP-03（P0）动态下标数组元素移出/覆盖：根数组元素级运行时 drop 标志——`let x = a[i]`/`if c { let x = a[i] }`/`return a[i]`/`take(a[i])` 运行时清实际元素 flag、释放按元素守卫（c=false 不再泄漏整数组；c=true 其余元素照常析构、不双 free）；`a[i] = new` 按元素 flag 守卫旧值并只置实际元素 flag；move_check `#*` 通配；`array_elem_flags.rs` 2→4；测试 1678→1680；H3 仍过

> 台账：**B2** `docs/l9.5/mainline-40-rounds-2026-12-20-b2.md` R16（用户 2026-12-20 约 21:5x：清除旧批次待发送自动目标、重开 40 轮 B2 R1–R40、每轮结束自动下一轮）；起点 HEAD `23252b6`（B2-R15 收口）。
> 性质：**GAP-03（P0）动态下标元素级**（`crates\l-mir\src\lower.rs` + `crates\l-borrow\src\move_check.rs`；复用 R11/R12 元素 `<fflag>` 机制）→ 按 D91：**precheck + 全量门 + 完整 conformance**。
> 诊断码仍 **102**（零新码；复用 `E-USE-AFTER-MOVE`/`E-DOUBLE-DROP`/`E-INDEX-OOB` 等）；内建名仍 **32 行**；**测试 1678 → 1680（+2：`array_elem_flags.rs` 2→4）**；文法仍 69/95/17。

## 1. 背景（R11/R12/R14 边界 → R16）

- R11 常量下标 `#i` 元素标志、R12 未初始化根全叶、R14 Box 深路径均已落地；但**动态下标** `a[i]`（`i` 非字面量）在 `move_key`/`place_key` 中退化为**整根**：
  - `let x = a[i]`（`a: [String; N]`）把整根 `a` 标 moved → 作用域末跳过整数组 → **其余 N−1 个元素全部泄漏**（若在 `if c` 内则 c=false 连 x 也不存在，**整数组泄漏**）；`return a[i]`/`take(a[i])` 同样泄漏兄弟；
  - 动态 move 后对 `p.a[i]`（字段数组）连 `p.k` 都被 `E-USE-AFTER-MOVE`（根整移）；
  - `a[i] = new` 原本可用（`drop(a[i])` 旧值 + 整数组释放），但与动态 move 组合会漏/错。
- 目标：根数组动态下标元素 move/覆盖按**运行时元素 flag** 精确析构；静态保守（动态 move 后该数组元素读/再次动态 move/整根 move 仍拒绝，与旧行为一致且不放行未证明安全的使用）。

## 2. 设计（B2-R16）——根数组动态下标：全元素 `<fflag>` + 运行时索引链 + `#*` 通配

- **检测** `dynamic_elem_roots(f, types)`：已初始化 owned 根数组（参数 / `let x = ...` 且 `T` needs_drop、`N>0`）中出现动态下标 `a[i]`（`base` 直接是 `Local`、`index` 非 `Int` 字面量；任意位置：move/赋值/读/实参/聚合）。过滤：整根条件消费根（R4 `flag_candidates`）与未初始化根全叶（R12）跳过（边界）。**只收根数组**；字段数组 `p.a[i]`、Box 内数组、嵌套数组不在此。
- **安装**（`install_dynamic_elem_flags`；Let 有初值 / 参数处，初值存好之后）：为全部元素 `["#0"]..["#N-1"]` 装 `<fflag:#mir根:名.#k>`（初值 **true**）；并入既有 `field_flag_roots`（与 R11 常量下标候选共用，缺失才装）；记录 `dynamic_elem_roots`。
- **动态 move**（`mark_place_moved` 特判：地点恰为 `[Index{const_index:None}]` 且根在 `dynamic_elem_roots`）：发出运行时清 flag 链 `for k: if i == k { flag_k = false }`（每元素一个 `eq + SwitchInt` 块）；静态记通配 moved **`["#*"]`**（不标整根、不动其他元素 flag、不触发 R4 整根清理）；`x` 接管元素。
- **动态赋值** `a[i] = new`：
  - `drop_old_for_assign` 特判：`for k: if i == k { switch flag_k { true → drop(a[i]) ; false → skip } }`（动态下标 Drop 位置 → `place_key` `["#*"]`；旧值仅在 flag=true（元素存在）时析构，已 move 的 flag=false 跳过 → 不双 free）；
  - 赋值后 `mark_place_initialized` 特判：`for k: if i == k { flag_k = true }`（只置实际元素，不置全部）；
  - `unmark_place` 对动态目标**保留** moved 通配（不静态放行可能已移走元素）；
  - `same_place` 对含动态下标的地点禁用（避免 `a[j] = a[i]` 被误当自赋值跳过旧值守卫/源 move）。`Assign` 既有流程（RHS 落临时 → 旧值析构 → 赋值 → 初始化）保持不变。
- **释放**（既有 R9/R11 机制直接生效）：候选=全部元素 `["#k"]`；作用域末/返回块/覆盖旧值按 `switch flag_k → drop(a[#k])` 逆序守卫——未 move 元素 flag=true → 析构；已 move 元素 flag=false → 跳过；`x`/接收者正常析构 → **c=false 不再泄漏整数组、c=true 不双 free**。
- **move_check**（`crates/l-borrow/src/move_check.rs`，`l-borrow` 仅此文件）：
  - `place_key`：`Index { const_index: None }` 且此前无字段（根数组）→ 段 `#*`；字段数组等仍退化根；
  - `paths_overlap` 通配化：`#*` 与任意 `#i` 段相交（`seg_eq`）；`is_moved`/`check_place`/Assign overlap 自动保守（动态 move 后读 `a[0]`/`a[j]`/`a` 均 `E-USE-AFTER-MOVE`）；
  - `unmark_place`：路径含 `#*` → 不清（保留通配 may-moved）；
  - `Drop` 分支：动态下标 Drop（`#*`）只做存在性检查（与等长通配 moved 不算祖先/后代）且**不标 moved**（旧值析构后紧随赋值重新初始化；用户 `drop(a[i])` 被 checker 拒）；
  - `FlagGuard`/`<fflag>` 机制零改动（元素守卫 `drop(a[#k])` 在 flag=true 分支入口清 `#k` 子树 moved；通配 `#*` 不与 `#k` 等长/前缀 → 不误报；释放为末段，无后续使用）。
- **交互**：常量下标 move/赋值（R11/R12 钩子 `#k`）、整数组 move（清全部 flag、`moved` 根 []）、整数组赋值（`emit_remaining_drops` 元素守卫 + 全置 true）、Copy 数组（`elem` 非 needs_drop → 不装 flag，行为不变）、只读动态下标（`string_len(a[i])`：装 flag 但全 true，释放守卫等价析构全部；无 moved）。

## 3. 行为（探针 + 测试；两路 `--run` exit 0；MIR 形状已核）
| 形态 | 结果 |
|---|---|
| `let x = a[i]`（3 元素，i=0/1/2） | run 0；MIR：flags `_9/_10/_11=true` → 索引链 `eq/SwitchInt` 清实际元素（`_9=false` 等）→ `_12 = _2[_0 x 24]` → 释放 `switch _11 → drop(_2[#0])`/`switch _10 → drop(_2[#1])`/`switch _9 → drop(_2[#2])` + `drop(_12)`；c 路径 moved 元素 flag false 跳过、其余照常析构 |
| `if c { let x = a[i] }` | c=false：全部 flag true → 全部元素守卫 drop（**不再泄漏整数组**）；c=true：x 接管 i、其余析构；run 0 |
| `return a[i]`（`fn pick(a: [String;2], i) String`） | 返回元素移出 → 释放块守卫掉兄弟元素；run 0 |
| 用户函数实参 `take(a[i])` / 参数数组 `first(a, i)` | 实参 move 清 flag + 通配；被调方接管；释放守卫兄弟；run 0 |
| 只读 `string_len(a[i])`（含循环内） | 无 moved；释放守卫全部元素（等价）；run 0 |
| 动态读后 const move `let n = string_len(a[i]); let x = a[0]` | const move 清 `#0` flag；释放守卫 `#0` skip、`#1` drop；x drop；run 0 |
| Copy 数组 `let x = a[i]`（`[i64;3]`） | 不装 flag（非 owned 元素），行为不变；run 0（i=0 → 0；i=2 → 22） |
| `a[i] = new`（i=0/1；连续两次覆盖） | run 0；MIR：`for k: if i==k { switch flag_k → drop(a[i]) }` 旧值守卫 → `_2[i] = _new` → `for k: if i==k { flag_k = true }` → 释放守卫；结果值 5/6 正确 |
| 条件内 `a[i] = new`（c=false/true） | run 0（c=true 后读 `a[0]`/`a[1]` 正常，无 `E-USE-AFTER-MOVE`） |
| 动态 move 后覆盖：`let x = a[i]; a[j] = new`（i=0/1/2 × j=1/0/2/0） | run 0、不双 free（旧值按 flag 守卫；已 move 元素 skip；新值置 flag；通配保留 → 之后若读数组保守拒绝） |
| 动态 move 后读元素 `string_len(a[0])` / 再次动态 move `a[j]` / 整根 move `let y = a` | `E-USE-AFTER-MOVE`（通配 overlap；与旧行为一致保守） |
| 循环内动态 move `for k in 0..2 { let x = a[i] }` | `E-USE-AFTER-MOVE`（回边通配；保守拒绝） |
| 自赋值 `a[i] = a[i]` / 互赋 `a[j] = a[i]`（之后读数组） | `E-USE-AFTER-MOVE`（动态地点不判同地点、通配保留；保守边界） |
| 字段数组 `p.a[i]`（`struct P { a: [String;2], k: i64 }`） | 仍整根保守：`let x = p.a[i]; return p.k` → `E-USE-AFTER-MOVE`（R16 只收根数组；边界） |

## 4. 测试（`array_elem_flags.rs` 2→4；测试 1678→1680；bins 127）
- **`dynamic_index_element_moves_use_runtime_element_flags`**：`straight`（3 元素 × i）、`cond`（c=false/true × i）、`pick`（return a[i]）、`first`（参数数组 move）、`call_arg`（take(a[i])）、`read_only`、`read_then_const_move`、`copy_dyn`、`dyn_read_in_loop`；主函数 15 路断言 + `--run` exit 0；MIR：`= const false` ≥8、`switch copy _` ≥30、`drop(_` ≥10。
- **`dynamic_index_overwrite_and_boundaries`**：`dyn_assign`、`overwrite_twice`、`assign_after_move`（4 组 i/j）、`cond_dyn_assign`；10 路断言 + run 0；MIR `= const true` ≥8；7 负例：动态 move 后读元素 / 再次动态 move / 整根 move / 循环内动态 move / 自赋值 / 互赋 / 字段数组 `p.a[i]` → 均 `E-USE-AFTER-MOVE`。
- `array_elem_flags.rs` 注释边界更新（动态下标从「仍走旧保守路径」→「R16 已做根数组；字段/Box/循环/自赋值等仍边界」）；原 R11 动态边界子用例保留（两路 run 0，现走元素 flag）。
- **回归**（R16 改动后跑）：`array_init` 2、`checks` 383/1 ignored、`box_field_move` 6、`box_heap` 5、`init_flow` 10、`field_moves` 3、`move_borrow`、`nll` 2、`enum_drop` 3、`partial_init` 2、`tuple_syntax` 6、`tuple_struct` 2、`for_borrow`、`real_bench` 5、`closure_owned_capture` 3、`ref_container_borrow` 2、`hashmap` 5、`target32_*`、`user_addr_limit_32` 3、`cli` 64、`fmt` 7、`test_cmd` 26、`dap` 107 全过；`l-frontend`/`l-types`/`l-hir`/`l-mir`/`l-borrow`/`l-codegen-llvm` 全过（67 行/993 passed/0 failed/1 ignored）。
- `evidence-counts -Update`：bins **127**、tests **1684**、ignored 6、cargo-passed **1678**、门预期 **1680** = manifest ✓。

## 5. 性能/H3（B2-R16 后）
`scripts\stress-h3.ps1 -Scale 1.0`（2026-12-21 10:2x）：10k-fn 2.04s/179.6MB；10k-fields 0.23s/4.7MB；**100k-lines 2.16s/250.9MB**（预算 10s/2048MB）；200-deep 0.24s exit1；many-blocks-4k 0.72s/57.7MB；test 5.45s；**H3 STRESS PASSED**（硬预算下）；H3 用例无动态下标 owned 数组；100k 行 2.19→2.16s（噪声内）；readall 40k 不受影响（R7 边界 ~14.9s）。

## 6. precheck、门、提交（回填）
- 测试数：1678 → **1680**（+2）；诊断码 **102**；内建名 **32 行**；文法 69/95/17。
- precheck 1（2026-12-21 06:05:43–06:10:20，≈277.3s；开跑 HEAD `23252b6`（B2-R15 收口；修复 AI 窗口 423–462 已收尾；D91 门中只读/待命）+R16）：musl 0、crates 0、lanc 定向 0（67 行/995 passed/0 failed/1 ignored：`array_elem_flags` **4**、`checks` 383/1 ignored、`box_field_move` 6、`init_flow` 10、`tuple_syntax` 6 等；未含 conformance 15）、fmt 0、evidence-counts 0 → **clippy 101**（`move_check.rs:66` `unreachable pattern`：`place_key` 的 `Projection` 四臂已全覆盖，`_ =>` 冗余）→ 修复（删 `_` 臂）+ fmt + `cargo clippy -p l-borrow -p l-mir -p lanc --all-targets -- -D warnings` **0**；**precheck 2**（06:10:36–06:13:51，≈194.6s；紧凑重跑）：musl 0、`l-borrow`+`l-mir` 0、lanc 定向（`array_elem_flags`/`array_init`/`checks`/`box_field_move`/`init_flow`/`field_moves`/`move_borrow`）0、**clippy 0**、fmt 0、evidence-counts 0 → **17 行 / 469 passed / 0 failed / 1 ignored**。
- **官方门尝试 1 通过（precheck 2 后；2026-12-21 06:13:51–06:25:15，≈683.4s；开跑 HEAD `23252b6`（B2-R15 收口；树含 R16 未提交改动；D91 门中修复 AI 只读/待命 → 窗内无提交）**：**exit 0 / 1680 passed / 0 failed / 6 ignored / 144 行 / 683.4s / `QUALITY GATE PASSED` / 门后孤儿 0**；fmt 0、clippy 0、Linux musl 过；QEMU boot smoke + H1 fuzz；`array_elem_flags` 4、`array_init` 2、`checks` 383/1 ignored、`box_field_move` 6、`box_heap` 5、`init_flow` 10、`tuple_syntax` 6、`tuple_struct` 2、`for_borrow`、`conformance` 15（完整）、`grammar_contract` 5、`real_bench` 5、`nll` 2、`cli` 64、`dap` 107 等；`evidence counts` 门内 `EVIDENCE COUNTS OK`。**P-51**：窗内无提交（`23252b6..HEAD` 空）→ 无需 P-51 复跑（门即稳定树）；**最终 1680 = 门 1680 + 0**（R15 1678 + `array_elem_flags` +2）。**D91 实测**：precheck 2 次（clippy 101 → 修复 → 0）+ 门 1 次；无门重试/无并发 flake；门 683.4s；一次通过；conformance 完整。
- **P-51**：窗内无提交 → 无需 P-51 复跑（门即稳定树；R16 改动在门快照工作树内）；见上。
- 最终：**1680 = 门 1680 + 0**；**提交**：**`70a1157`**（`lower.rs` + `move_check.rs` + `array_elem_flags.rs` 2→4 + `evidence-counts.json`、R16 证据、P-95、21 §328、22 GAP-03、17 GL-04a、三环 + 状态提交）；CI：R15 `23252b6` ci+release success（`aded00d` 无 runs）；R14 `e6cc374` ci+release success；**R16 `70a1157` 推送后 pending（B2-R17 回填）**；**门后孤儿 0**。

## 7. 边界（如实）与后续
- **仍保守拒绝（`E-USE-AFTER-MOVE`）**：动态 move 后**任何**数组元素读/再次动态 move/整根 move；`a[i] = a[i]` 自赋值与 `a[j] = a[i]` 互赋后读（动态地点不做同地点判定；通配保留）；循环内动态 move（回边通配）；**字段数组 `p.a[i]`**、Box 内数组（R14 `p.arr[i]` 边界保留）、嵌套数组、未初始化根（R12 全叶边界）**未纳入**（仍整根保守）；动态下标 + 字段 `a[i].s` 移动回退整根（边界，可能泄漏，不双 free）；`&mut a[i]`/`a[i]` 借用写回未单独测；`Vec`/`HashMap` 动态元素不在此；`const fn` 动态下标不在此。
- **未做/未测**：运行期分配计数（泄漏修复以 **MIR 元素 flag 链 + 守卫析构 + 两路 run + 覆盖组合** 为证据）；`a[i]` 越界 panic 与 flags 交互（越界 trap 先于 flag 清；既有 bounds check 保持）；`for k in 0..N { a[k] = ... }` 常量循环下 flag 全置；动态 read 会装 flags 导致 MIR 体积增大（守卫数量 O(N)；只读场景等价析构；大数组性能未测）；`while` 条件含 `a[i]` 读（装 flags，无 move）未测；`if` 分支内动态 move 的 join（c=false 全 flag true/c=true 清实际元素）已由 `cond` 覆盖两路；动态 assign 后通配保留使后续读保守（可改用整数组赋值/新局部）。
- **验证口径**：探针 13 例 + 测试 2 文件（正例 25 路、负例 7 类）+ MIR（flag 初值/索引链清置/旧值守卫/元素守卫 drop）+ 回归 67 行 + 文法合同不变；未做形式化 move/borrow 等价证明。
- 仍缺（D90 全部 1.0 必做）：GAP-03 余项（字段数组/Box 内动态下标、FnMut/FnOnce、`*r` 引用 T、自定义迭代器、OQ-U-07/08/09/线程锁 SMP）；GAP-07 `validate`/EFAULT/页表/CR3/32 位 hosted-内核堆/`cap_revoke_all(domain)`/TOCTOU/DMA；GAP-25 H3 连续夜间/Linux 宿主原生全量/多机 RSS/parser 形式等价/liveness worklist（readall 40k 14.9s）；GAP-19/GL-04f 余项（`if let`/`while let`/`let ... else`/元组·结构体模式 match/模式糖/`fmt` 折行）；GL-11c 余项；GL-11a/b/d/f–k；GL-08/09/10；手册/dogfood/契约；COMMON-01。
- **GAP-03 仍 🟡（根数组动态下标已做；字段/Box 内动态下标、FnMut 等余项仍在）；GAP-07/25/30 仍 🟡；GAP-19/GL-04f 仍 🟡；Gate-L 未过、无发布**；诊断码 **102**；测试 **1680**；文法 69/95/17。
