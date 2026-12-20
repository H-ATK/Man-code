# GAP-03（P0）字段级混合路径扩展：未初始化声明根（`let mut p: P`）的**全叶** drop 标志——条件字段 move / 条件（部分）字段初始化不再泄漏（c=false 按叶守卫析构；c=true 接管/跳过）；`init_flow.rs` 8→10；测试 1671→1673；H3 仍过

> 台账：**B2** `docs/l9.5/mainline-40-rounds-2026-12-20-b2.md` R12（用户 2026-12-20 约 21:5x：清除旧批次待发送自动目标、重开 40 轮 B2 R1–R40、每轮结束自动下一轮）；起点 HEAD `34034b2`（B2-R11 收口）。
> 性质：**GAP-03（P0）字段级混合路径扩展（未初始化声明根）**（`crates/l-mir/src/lower.rs`；`l-borrow` 零改动——`<fflag>`/`<init-flag>` 路径与 move_check 守卫机制通用）→ 按 D91 本地 **precheck + 全量门 + 完整 conformance**。
> 诊断码仍 **102**（零新码；复用 `E-USE-AFTER-MOVE`/`E-UNINIT-USE`/`E-DROP-REF` 等）；内建名仍 **32 行**；**测试 1671 → 1673（+2：`init_flow.rs` 8→10）**。

## 1. 背景（R9–R11 边界 → R12）

- R9/R10/R11 的 `<fflag>` 只装**已初始化**根（`let p = ..` / 参数）；`let mut p: P`（未初始化声明，R19 `<init-flag>` 管整根）被排除 → 字段条件 move / 条件字段初始化仍泄漏：
  - `let mut p: P; p.s = ..; p.t = ..; p.n = 1; if c { let x = p.s }`（c=false）→ **p.s 泄漏**（MIR 无 `_2.s` drop；R19 根 flag 只按静态 moved 强制析构剩余字段）；
  - `let mut p: P; p.s = ..; if c { let x = p.s }`（c=false）→ **p.s 泄漏**（根 flag false → 走 init_fields 静态路径且无条件? 实测无 drop）；
  - 只初始化单字段 `let mut p: P; p.s = ..` 后条件 move 同；
  - `let mut p: A; p.arr[0] = ..; p.arr[1] = ..; p.n = 1; if c { let x = p.arr[0] }`（c=false）→ **元素泄漏**；
  - **条件部分字段初始化**：`let mut p: P; if c { p.s = .. }`（c=true）→ **p.s 泄漏**（R19 只在「所有字段齐 → 根 flag true」时整根 Drop；部分初始化无叶级标志，`emit_init_field_drops` 在根 flag false 分支不覆盖该路径）。
  - 实测以上修复前**无双 free**（run 0）；全字段条件初始化（`if c { p.s; p.t; p.n }`）已由 R19 根 flag 整根 Drop 处理（`switch flag → drop(_2)`），正确但粗粒度。
- 用户可观察：未初始化声明根的字段级混合路径仍是泄漏边界（`init_flow.rs` 头注明「字段级循环携带/条件字段级初始化未设运行时标志」）。

## 2. 设计（B2-R12）——未初始化声明根的**全叶 drop 标志**

- **全叶路径** `owned_leaf_paths(types, ty)`：owned 类型递归展开——Struct 字段、Tuple 下标、Array `#i`（元素 owned 时按 `#0..#N-1`）；String/Vec/Enum/Closure/HashMap 等 owned 原子类型为叶（drop 整值）；**遇 Box/Ref → None**（该根不做全叶模式，保持旧行为/边界）；无 owned 叶 → 空（不装）。
- **候选根** `leaf_flag_candidates`：`owned && !init`（`let mut p: T` 无初值）；有**条件字段/元素使用**（`cf_fields` 含 move/读/写，含条件字段初始化）；无整根条件消费（`cf_use`/`cf_drop` —— 整根条件 move/drop 仍交 R19 根 flag，边界）。
- **安装**（Let 分支 `init.is_none()`）：`install_field_flags(root, name, leaves, **false**)` → 每个叶一个 `<fflag:#mir根:名.叶路径>`（初值 **false** = 未初始化/不在）；`all_leaf_roots.insert(root)`；在根与 R19 `<init-flag>` 之后分配（`drop_flag_locals` → 根析构后才 StorageDead）。
- **叶 may-init（`leaf_may: HashSet<(根,叶路径)>`）**：流不敏感 may 集——`note_place_initialized_field_flags` 每次置叶 flag 时同时记入；`lower_if` 在 then/else 两侧快照、落空分支取并集（对照 R8 `may_init`/R4 `flag_def_false`）。用途：**永不初始化过的叶不发释放守卫 / 旧值守卫**（避免死守卫；如 `if c { arr[0]=.. } else { arr[0]=.. }` 的两个分支首次赋值不再发旧值守卫，`array_init` 16/17 的 MIR/IR drop 计数保持 1/0）；循环内 `maybe_prev_iter`（根声明在循环外）→ 视为可能已有旧值，发守卫。
- **置/清**（复用 R9 钩子，对叶路径前缀比较）：
  - `mark_place_initialized` → `note_place_initialized_field_flags`：字段初始化 `p.s = v` 置叶 `["s"]` true；`p.arr[0] = v` 置 `["arr","#0"]`；`p.q = Q(..)` 置 `["q",*]` 后代；整根 `p = P(..)` 置全部叶 true；条件分支内按运行期路径生效（c 路径）。
  - `mark_place_moved`/`mark_local_moved` → `note_place_moved_field_flags`：移动叶清叶；移动祖先（`p.q`/`p.arr`/整根）清后代；整根 move 清全部叶。
- **释放/覆盖**：
  - `emit_remaining_drops`：`all_leaf_roots` → 若根被**直线整根 move**（`moved` 含根；全叶根不参与整根条件消费 → 整根 move 必为非条件）→ 无旧值直接返回；否则对 `leaf_may` 中的叶发**叶守卫** `emit_leaf_guarded_drops`（Struct/Tuple/Array 递归；叶仅 `switch flag_叶 → drop(leaf place)`；**不做静态 Drop**；非 may 叶跳过）；**绕过 R19 根 flag 分支**（否则整根 Drop 会与叶守卫重复）。
  - `drop_old_for_assign` 整根目标：`all_leaf_roots` → 根已整根 move → 无旧值；否则对 `maybe_prev_iter` 或 `leaf_may` 中的叶发叶守卫（未初始化叶 flag false → skip；已初始化未 move → drop；已 move → skip），随后赋值 + `mark_place_initialized` 全置 true；循环整根重赋值每轮按叶守卫析构旧值。字段目标（`p.s = ..`/`p.arr[0] = ..`）→ 对目标子树叶（`maybe_prev_iter`/`leaf_may`）发叶守卫；首次赋值无旧值守卫。
  - 显式 `drop(p)`：仅静态确定已初始化（全字段齐/整根赋值）才允许（既有 `is_initialized` 检查）；`mark_place_moved(root)` 清全部叶 → 叶守卫跳过；部分初始化 `drop(p)` 仍 `E-UNINIT-USE`。
- **整根回落（`leaf_whole_safe`）**：全叶根若**静态所有路径都已整体初始化**（`initialized` 且 `may_init`）且**没有任何字段被移动**（`moved` 无该根字段项），释放/覆盖旧值回落 R19 整根路径（`emit_flag_guarded_drop` → `drop(root)`）——与叶守卫运行期等价，保持既有 `drop(h)` 整根 MIR/IR 形状（`partial_init` 13「两分支全字段齐 → drop(_1)」、`array_init` 16/17 的 MIR/IR drop 计数断言原样通过）。有字段 move（含条件 move/元素 move）或部分/条件初始化 → 走叶守卫。
- **读/初始化检查不变**：`initialized`/`init_fields`/`may_init`/R19 根 flag 仍照旧更新 → 条件初始化后**读**仍按 must-init（`E-UNINIT-USE`）；循环携带**字段**首次初始化仍 `E-UNSUPPORTED`；根 flag 对全叶根在 MIR 中仍赋值但释放不再读（`emit_flag_guarded_drop*` 不发射）。
- **move_check 零改动**：叶守卫为 `<fflag>` switch + `Drop` 叶地点（路径与 `place_key` 同形：`#i`/字段/嵌套）；`apply_flag_guards` 清叶/后代 may-moved；整根 move 清叶由 lower 生成 `= const false`（与 R9/R10/R11 同型）。边界负例 `E-USE-AFTER-MOVE` 与既有 R9 一致。

## 3. 行为（探针 + 测试；两路 `--run` exit 0；MIR 形状已核）
| 形态 | 结果（修复前 → 修复后） |
|---|---|
| 全字段初始化 + 条件字段 move（c=false） | 泄漏 → **叶守卫 `switch _4 → drop(_2.s)` / `switch _5 → drop(_2.t)`**；c=true x 接管、`_4=false` skip；run 0 |
| 只初始化单字段 + 条件 move（c=false） | 泄漏 → **drop(_2.s)**；`t` 叶 flag false skip；run 0 |
| 整根赋值后条件字段 move | 泄漏 → 叶守卫；run 0 |
| 未初始化根数组字段：`arr[0]`/`arr[1]` 初始化 + 条件 `arr[0]` move | 泄漏 → **叶 `#0`/`#1` 守卫（`drop(_2.arr[...])`）**；run 0 |
| 条件全字段初始化 `if c { s; t; n }` | 根 flag 整根 Drop → **叶守卫（`_4`/`_5` 分别）**；c=true 各自 drop、c=false skip；run 0 |
| 条件**部分**字段初始化 `if c { p.s = .. }` | c=true 泄漏 → **`_4=true` → 守卫 drop(_2.s)**；c=false flag false skip；run 0 |
| 条件初始化 `p.t` + 随后移动已初始化 `p.s` | c=true：x 与 t 均析构；c=false：t flag false skip、x 析构；run 0 |
| 循环整根重赋值 `for i in 0..2 { p = P(..) }` | 每轮旧值按叶守卫析构（首轮 flags false → skip）；run 0；循环后读 `p.n` 仍 `E-UNINIT-USE`（must-init，既有语义） |
| 未初始化根**整根**条件 move（`if c { let y = p }`） | 非全叶模式（`cf_use`）→ R19 旧路径；两路 run 0（不变） |
| 未初始化根带 Box 字段（`p.b.s` 条件 move） | `owned_leaf_paths` 遇 Box → None → 旧行为（c=false 可能泄漏、不双 free）；两路 run 0——边界 |
| 条件 move 后读同字段（部分/全初始化） | `E-USE-AFTER-MOVE`（未变） |
| 条件 move 后 `drop(p)` | `E-USE-AFTER-MOVE`（未变） |
| 部分初始化时 `drop(p)` | `E-UNINIT-USE`（「读取未初始化的局部 `p`：先初始化…」；未变） |

## 4. 测试（`init_flow.rs` 8→10；测试 1671→1673；bins 127）
- **`uninit_root_field_conditional_move_uses_leaf_drop_flags`**：`partial_cmove`、`partial_only_cmove`、`whole_then_cmove`、`arr_cmove`、`cond_init_all`、`cond_init_partial`、`cond_init_move`、`loop_reinit`、`whole_cf_move`、`box_boundary`；两路 `--run` exit 0；MIR 断言：`.s)` ≥3、`.t)` ≥2、`.arr[` ≥1、`= const false` ≥8、`= const true` ≥6、`switch copy _` ≥16。
- **`uninit_root_field_conditional_move_diagnostics`**：负例 4——条件 move 后读（部分/全初始化）→ `E-USE-AFTER-MOVE`；条件 move 后 `drop(p)` → `E-USE-AFTER-MOVE`；部分初始化 `drop(p)` → `E-UNINIT-USE`（「先初始化」）。
- **回归**：`checks` 383/1 ignored、`array_elem_flags` 2、`array_init` 2、`box_field_move` 4、`box_heap` 5、`field_moves` 3、`move_borrow`、`nll` 2、`enum_drop` 3、`partial_init` 2、`tuple_syntax` 3、`tuple_struct` 2、`real_bench` 5、`closure_owned_capture` 3、`ref_container_borrow` 2、`for_borrow` 2、`hashmap` 5、`target32_*`、`user_addr_limit_32` 3、`cli` 64、`fmt` 7、`test_cmd` 26、`dap` 107 全过；`l-frontend`/`l-types`/`l-hir`/`l-mir`/`l-borrow`/`l-codegen-llvm` 全过。
- `evidence-counts -Update`：bins **127**、tests **1677**、ignored 6、cargo-passed **1671**、门预期 **1673** = manifest ✓。

## 5. 性能/H3（B2-R12 后）
`scripts\stress-h3.ps1 -Scale 1.0`（2026-12-21 04:0x）：10k-fn 2.03s/178.8MB；10k-fields 0.25s/4.7MB；**100k-lines 2.16s/250.6MB**（预算 10s/2048MB）；200-deep 0.24s exit1；many-blocks-4k 0.75s/64.2MB；test 5.48s；**H3 STRESS PASSED**（硬预算下）；R12 只对未初始化声明根（含条件字段/元素使用）加叶标志与扫描；H3 用例无未初始化根；100k 行 1.92→2.16s（噪声内）；readall 40k 无未初始化根不受影响（R7 边界 ~14.9s）。

## 6. precheck、门、提交（回填）
- 测试数：1671 → **1673**（+2）；诊断码 **102**；内建名 **32 行**。
- precheck 1（03:52:27–03:57:03，≈276.7s）：musl 0/crates 0/lanc 定向 0/fmt 0/evidence-counts 0 → 67 行/988 passed/0 failed/1 ignored（测试全过）；**clippy 101**（`lower.rs` `id.0 as u32` 冗余 cast）→ 改 `id.0`；未跑门。
- precheck 2（03:57:26–04:02:36，≈310.1s）：musl 0/crates 0/lanc 定向 0/**clippy 0**/fmt 0/evidence-counts 0 → 67 行/988 passed/0 failed/1 ignored。
- **官方门尝试 1 通过（2026-12-21 04:02:36–04:13:51，≈675.2s；开跑 HEAD `34034b2`（B2-R11 收口；树含 R12 未提交改动；D91 门中修复 AI 只读/待命 → 窗内无提交）**：**exit 0 / 1673 passed / 0 failed / 6 ignored / 144 行 / 675.2s / `QUALITY GATE PASSED` / 门后孤儿 0**；fmt 0、clippy 0、Linux musl 过；QEMU boot smoke + H1 fuzz；`init_flow` 10、`checks` 383/1 ignored、`array_init` 2、`array_elem_flags` 2、`box_field_move` 4、`conformance` 15（完整）、`tuple_syntax` 3、`tuple_struct` 2、`real_bench` 5、`nll` 2、`cli` 64、`dap` 107 等；`evidence counts` 门内 `EVIDENCE COUNTS OK`。**P-51**：窗内无提交（`34034b2..HEAD` 空）→ 无需 P-51 复跑（门即稳定树）；**最终 1673 = 门 1673 + 0**（R11 1671 + `init_flow` +2）。**D91 实测**：precheck 2 次（首轮 clippy 修）+ 门 1 次；无门重试/无并发 flake；门 675.2s；一次通过；conformance 完整。
- **P-51**：窗内无提交 → 无需 P-51 复跑（门即稳定树；R12 改动在门快照工作树内）；见上。
- 最终：**1673 = 门 1673 + 0**；**提交**：**`cee1876`**（`l-mir/src/lower.rs`、`lanc/tests/init_flow.rs` 8→10、`evidence-counts.json`、R12 证据、P-91、21 §324、22 GAP-03、17 GL-04a、三环 + 状态提交）；CI：R11 `34034b2` ci+release success（`1f7f56f` 无 runs）；**R12 `cee1876` 推送后 pending（B2-R13 回填）**；**门后孤儿 0**。

## 7. 边界（如实）与后续
- **不做全叶标志（保持旧行为）**：owned 树含 **Box/Ref** 的未初始化根（`owned_leaf_paths` → None；Box 字段条件 move 仍可能泄漏、不双 free）；**整根**条件消费（`cf_use`/`cf_drop`）的未初始化根（R19 根 flag 路径，整根语义）；**无任何条件字段/元素使用**的未初始化根（旧 R19 路径：全字段条件初始化仍整根 Drop；部分条件初始化可能泄漏——`if c { p.s = .. }` 本身即条件字段写 → 现在会进入全叶模式）；
- **未支持/未测**：循环携带**字段**首次初始化仍 `E-UNSUPPORTED`；未初始化根的**条件读**仍 `E-UNINIT-USE`（must-init；叶 flag 只用于析构）；未初始化根 **Box/Ref** 字段、`Enum` 内部 move（match 传值）、动态下标元素条件 move（`p.arr[i]`：inner Field 记录使根进全叶模式，但动态 move 清全部叶 → c=true 其余叶泄漏、不双 free；直写/条件元素 move 未单独测）、数组在 Tuple/Box 内、`for` 遍历下条件字段 move 未单独测；
- **验证口径**：泄漏修复以 **MIR 叶守卫形状（`switch` + 叶 `drop` + `= const true/false`）+ 路径分析 + 两路 run** 为证据；未做运行期分配计数；叶初始化/移动语义人工核对并断言。
- **MIR 形状兼容**：`partial_init` 13/14（静态全字段齐/全字段线性写）与 `array_init` 16/17（两分支部分/全部元素初始化）在原断言下通过——前者走 `leaf_whole_safe` 整根回落；后者 16 因 `leaf_may` 只对可能初始化叶发守卫（1 个元素 drop、无旧值死守卫），17 因整根 move 后早退。开发中曾出现两处 shape 断言失败（`array_init` 16 left=4、`partial_init` 13 无 `drop(_1)`），由 `leaf_may`+`leaf_whole_safe` 修正而非改测试。
- 仍缺（D90 全部 1.0 必做）：GAP-03 动态下标元素移出/FnMut/FnOnce/`*r` 引用 T/自定义迭代器/OQ-U-07/08/09/线程锁 SMP；GAP-07 `validate`/EFAULT/页表/CR3/32 位 hosted-内核堆/`cap_revoke_all(domain)`/TOCTOU/DMA；GAP-25 H3 连续夜间/Linux 宿主原生全量/多机 RSS/parser 形式等价/liveness worklist（readall 40k 14.9s）；GAP-19/GL-04f 余项（`if let`/`while let`/`let ... else`/`for (a,b)`/元组·结构体模式 match/单元素元组/模式糖/`fmt` 折行）；GL-11c 余项；GL-11a/b/d/f–k；GL-08/09/10；手册/dogfood/契约；COMMON-01。
- **GAP-03 仍 🟡（已初始化根字段/Box/常量下标元素、未初始化根全叶已做；动态下标、Box in uninit、FnMut 等余项仍在）；GAP-07/25/30 仍 🟡；GAP-19/GL-04f 仍 🟡；Gate-L 未过、无发布**；诊断码 **102**；测试 **1673**。
