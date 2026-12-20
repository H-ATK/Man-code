# GL-11c/GAP-03：多级 `Box` 自动解引用 + `Box` 内数组/元组字段与条件 move——`Box<Box<Q>>` 字段/覆盖/整根移动、`Box<[String;2]>` 元素守卫/覆盖/整根移动、`Box<Box<(String,i64)>>.0`、`&Box<Box<Q>>.s`；嵌套泛型 `>>,` 解析修复；`box_field_move.rs` 4→6；测试 1675→1677；H3 仍过

> 台账：**B2** `docs/l9.5/mainline-40-rounds-2026-12-20-b2.md` R14（用户 2026-12-20 约 21:5x：清除旧批次待发送自动目标、重开 40 轮 B2 R1–R40、每轮结束自动下一轮）；起点 HEAD `9e8ef85`（B2-R13 收口）。
> 性质：**GL-11c/GAP-03（P0）深路径扩展**（`crates\l-frontend\src\parser.rs` 嵌套泛型闭合 + `crates\l-hir\src\check.rs` 字段/下标自动解引用链 + `crates\l-mir\src\lower.rs` 字段/下标读与地点自动解引用链；`l-borrow` 零改动——`move_key`/`place_key`/`derefs_borrowed_place` 已支持多层 `*`）→ 按 D91：**precheck + 全量门 + 完整 conformance**。
> 诊断码仍 **102**（零新码；复用 `E-FIELD-UNKNOWN`/`E-INDEX-OOB`/`E-USE-AFTER-MOVE` 等）；内建名仍 **32 行**；**测试 1675 → 1677（+2：`box_field_move.rs` 4→6）**；文法仍 69 规则/91 样本/16 决策。

## 1. 背景（R10–R12 边界 → R14）

- R10 把字段级 `<fflag>` 扩到 Box `*` 路径（`p.b.s` → `["b","*","s"]`），R11 扩到常量下标元素（`#i`），R12 扩到未初始化根全叶；但 R10 边界如实登记：**`Box<Box<Q>>` 多 `*`、`Box<[T;N]>`/`Box<(T,U)>` 字段/下标路径未测/未做**。
- 实测（R14 前）：
  - `struct P { b: Box<Box<Q>>, k: i64 }` → **`E-PARSE-TOKEN`「这里需要字段名，却看到`:`」**——嵌套泛型 `>>` 与字段分隔 `,` 交互：内层 `Box<Q>` 的 `eat_gt` 把 `>>` 拆成 `Shr` 并记 `pending_gt=1`，外层实参循环在 `parse_type` 返回后未检查 `pending_gt`，把**字段逗号**当成泛型实参分隔符，继续把 `k` 当第二个实参 → 后续字段解析错位。（`Box<Box<Q>>` 在单字段/参数/返回位置碰巧可用；`Box<Box<Q> >` 带空格可用。）
  - `let b: Box<Box<Q>>; b.s` → **`E-FIELD-UNKNOWN`「`Box` 指向的类型没有字段 `s`」**——checker/lower 的 Box 自动解引用只剥**一层**。
  - `p.arr[0]`（`arr: Box<[String;2]>`）→ **`E-TYPE-MISMATCH`「只有数组、切片和 `Vec` 能下标访问」**——checker/lower 下标路径不剥 Box。
  - `Box<(String,i64)>` 字段（`p.t.0`）此前已可用（R5 `&`/`Box` 元组一层）；R14 补 `Box<Box<(String,i64)>>`。

## 2. 设计（B2-R14）

- **parser 嵌套泛型闭合**（`parse_type` 泛型实参循环）：`args.push(self.parse_type())` 后若 `self.pending_gt > 0` → `break`（该 `>` 属于本层闭合；紧随的 `,` 是外层分隔符，如结构体字段 `b: Box<Box<Q>>, k: i64`）。`eat_gt` 既有 `Shr` 拆分/`pending_gt` 计数不变；`Vec<Box<Q>>`/`Result<Box<Q>, E>` 等同受益（`<` 侧 `pending_gt` 仅 `>` 方向）。
- **checker 字段访问**（`HirExprKind::Field`）：`Ref`/`Box` 合并为**任意层自动解引用链**（`loop { Ref{inner}|Box(inner) => t=inner }`），终点：`Tuple` → `tuple_field_access`；`Struct` → `field_by_name`；未知字段诊断沿用原消息（`Box` 指向 / 引用指向）+ help 注明可多级 `Box`。`TyData::Struct` 直接字段、`Slice/Str/UserSlice.len` 路径不变。
- **checker 下标**（`HirExprKind::Index`）：先剥 `Box` 链（`idx_base`；`box_derefs` 无需在此用），再走既有 `Array`/`Slice`/`Vec`/`Ref`（含引用链到 `Vec`）规则 → `Box<[T;N]>`、`Box<Vec<T>>` 可用；常量越界检查（`E-INDEX-OOB`）对 `idx_base` 生效；`Vec` 元素 Copy 限制不变（`Box<Vec<T>>` 同规则）。
- **lower 字段读/地点**（`HirExprKind::Field` 读路径 + `try_place` 写/借用/移动/删除路径）：同样构造 `deref_tys: Vec<TyId>`（任意层 `Ref`/`Box`），`lower_place(base)`/`try_place(base)` 后逐层 `Projection::Deref { ty }`；终点 `Tuple` → 数字字段（`.0` 等），否则 `field_by_name` + `Field` 投影；`uninit_read_ok` 仍按加完投影后的 `move_key` 判定（Box 自有 `*` 路径不视为借用；未初始化根含 Box 仍 R12 边界）。
- **lower 下标读/地点**（`HirExprKind::Index` 读路径 + `try_place`）：先剥 `Box` 链得 `box_derefs`/`idx_base`；`vec_derefs = box_derefs + refs`（`Box<Vec<T>>`/`&Vec`/`&mut Vec`/`&&Vec`…统一逐层 `Deref` 到 `Vec` 取 `ptr`/`len`）；数组分支 `idx_base` 为 `Array`，元素地点 = `base place` + `box_derefs` 逐层 `Deref` + `Index`（常量/动态边界检查照旧）；`base_size` 用 `idx_base`。
- **R10/R11/R12 机制自动衔接**（`l-borrow` 零改动）：
  - `move_key`/`place_key` 已对 `Deref` 逐层判 `Box` → 推 `*`（`p.b.s` → `["b","*","*","s"]`；`p.arr[0]` → `["arr","*","#0"]`）；`derefs_borrowed_place` 同样多层 Box 不算借用。
  - `field_chain_mir_path` 的 `while Box` 已多层 + `#i` 段（`p.b.s`→`["b","*","*","s"]`；`p.arr[0]`→`["arr","*","#0"]`；`p.t.0`→`["t","*","0"]`）。
  - `emit_guarded_children` 的 Box 分支**递归**处理嵌套 Box：内层 `*` 子节点守卫/静态析构 → 内层 `free(copy p.b.*)` → 外层 `free(copy p.b)`；`Box<[T;N]>`：候选 `["arr"]`（整 Box）守卫 → `*` 子节点 Array 元素（`#i`）守卫/静态 → `free(copy p.arr)`。
  - 覆盖（`p.b.s = new`/`p.arr[0] = new`）：`drop_old_for_assign` 字段目标 → `emit_guarded_field_drops` 按 `*`/`#i` 路径守卫旧值，再赋值置 true。
  - 条件 move 后读兄弟元素（`p.arr[1]`）→ R12 元素级路径允许（`#0`/`#1` 不相交）。

## 3. 行为（探针 + 测试；两路 `--run` exit 0；MIR 形状已核）
| 形态 | 结果（R14 前 → 后） |
|---|---|
| 结构体字段 `b: Box<Box<Q>>, k: i64` | 解析错 → 解析通过（`>>,` 不再吞字段逗号） |
| `Box<Box<Q>>` 字段读 / 条件 move `p.b.s` | E-FIELD-UNKNOWN → run 0；MIR：flags `_8`/`_9`（s 及其祖先？leaf 候选 `["b","*","*","s"]`）→ `_9=false` 清 flag → 释放守卫 `switch _9 → drop(_2.b.*.*.s)` + `free(copy _2.b.*)` + `free(copy _2.b)`；c=false 守卫析构 + 双层释放；c=true x 接管 + 双层释放 |
| `p.b.s = new`（条件 move 后覆盖） | 旧 s 按 flag 守卫析构（c=true skip；c=false 析构）+ 置 true；新 s 作用域末守卫；run 0 |
| 根 `let b: Box<Box<Q>>` 条件 `b.s` | E-FIELD-UNKNOWN → run 0（`["*","*","s"]` + 双层 Free） |
| 整根 `let x: Box<Box<Q>> = p.b`（条件） | 候选 `["b"]` 整 Box 守卫 + 双层 Free；`p.k` 仍可读；run 0 |
| `Box<Box<(String,i64)>>`：`p.t.0` 条件 move | 一层可用 → 多层可用；run 0 |
| `Box<[String;2]>`：`p.arr[0]` 条件 move | 下标拒绝 → run 0；MIR：`drop(_2.arr.*[#16])`（元素 1）/`[#17]`（元素 0）守卫 + `free(copy _2.arr)` |
| `p.arr[0] = new`（条件 move 后覆盖）+ 读 `p.arr[1]` | run 0；旧元素守卫 `drop(_2.arr.*[#19])` → 赋值 → flags true；兄弟读 2 |
| 条件 move `p.arr[0]` 后读兄弟 `p.arr[1]` | run 0（R12 元素级路径）；`return string_len(p.arr[1]) + p.k` = 11 |
| 整 `let x: Box<[String;2]> = p.arr`（条件） | 候选 `["arr"]` 整 Box 守卫 + `free(copy _2.arr)`；run 0 |
| `&Box<Box<Q>>`：`r.s` 读 | Ref→Box→Box→Q 自动解引用；run 0 |
| 未知字段：`Box<Box<Q>>.nope` / `&Q.nope` | `E-FIELD-UNKNOWN`「`Box` 指向的类型没有字段」/「引用指向的类型没有字段」（消息保留） |
| `Box<[String;2]>` 常量越界 `p.arr[2]` | `E-INDEX-OOB`「下标 2 越界：数组长度是 2」 |
| 条件 `p.b.s` move 后读 `p.b.s` | `E-USE-AFTER-MOVE`「`p` 已 move/drop，不能再用」 |
| 边界：`Box<[T;N]>` **动态下标** `p.arr[i]` | 仍保守标整根（`move_key` 动态 Index 退化根）：之后用 `p` → `E-USE-AFTER-MOVE`；不再用 `p` 时两路 run 0、不双 free（c=false 泄漏仍在） |
| 边界：`Box<Vec<T>>` 下标 | 未纳入（`box_new(vec_new())` 类型推断歧义 + `Vec` 非 Copy 元素既有边界）；`Box<[T;N]>` 是本次支持面 |

## 4. 测试（`box_field_move.rs` 4→6；测试 1675→1677；bins 127）
- **`nested_box_and_box_container_paths`**（19 路断言 + MIR）：`box_box_field`（p.b.s 条件 move）、`box_box_overwrite`（p.b.s=zzz）、`box_box_root`（根 b.s）、`box_whole_move`（整 `let x: Box<Box<Q>> = p.b`）、`box_tuple_multi`（`Box<Box<(String,i64)>>.0`）、`box_arr_elem`（p.arr[0] 条件 move）、`box_arr_overwrite`（p.arr[0]=zzz + 读 p.arr[1]）、`box_arr_sibling`（条件 move 后读兄弟）、`box_arr_whole`（整 `let x: Box<[String;2]> = p.arr`）、`box_ref_box`（`&Box<Box<Q>>.s`）；两路 `--run` exit 0；MIR：`free(copy _)` ≥4、`.b.*.*.s)` ≥2、`.arr.*[` ≥2、`switch copy _` ≥16。
- **`nested_box_and_box_container_diagnostics`**：负例 4（未知字段 Box / 未知字段引用 / Box 数组常量越界 / 条件 move 后读同字段）；边界：动态下标 Box 数组两路 run 0（不双 free、保守整根）。
- **回归**：`box_heap` 5、`init_flow` 10、`checks` 383/1 ignored、`array_init` 2、`array_elem_flags` 2、`field_moves` 3、`move_borrow`、`nll` 2、`enum_drop` 3、`partial_init` 2、`tuple_syntax` 5、`tuple_struct` 2、`for_borrow`、`real_bench` 5、`closure_owned_capture` 3、`ref_container_borrow` 2、`hashmap` 5、`target32_*`、`user_addr_limit_32` 3、`cli` 64、`fmt` 7、`test_cmd` 26、`dap` 107 全过；`l-frontend`（含 grammar_contract 5：69 规则/91 样本/16 决策/05 同步）/`l-types`/`l-hir`/`l-mir`/`l-borrow`/`l-codegen-llvm` 全过。
- `evidence-counts -Update`：bins **127**、tests **1681**、ignored 6、cargo-passed **1675**、门预期 **1677** = manifest ✓。

## 5. 性能/H3（B2-R14 后）
`scripts\stress-h3.ps1 -Scale 1.0`（2026-12-21 07:0x）：10k-fn 2.01s/178.0MB；10k-fields 0.24s/4.7MB；**100k-lines 1.96s/250.9MB**（预算 10s/2048MB）；200-deep 0.26s exit1；many-blocks-4k 0.71s/57.9MB；test 5.23s；**H3 STRESS PASSED**（硬预算下）；R14 只改 parser 泛型闭合 + 字段/下标自动解引用链（多一层循环）；H3 用例无嵌套 Box；100k 行 2.30→1.96s（噪声内）；readall 40k 不受影响（R7 边界 ~14.9s）。

## 6. precheck、门、提交（回填）
- 测试数：1675 → **1677**（+2）；诊断码 **102**；内建名 **32 行**；文法 69/91/16。
- precheck 1（05:04:30–05:09:18，≈287.6s）：musl 0/crates 0/lanc 定向 0/fmt 0/evidence-counts 0 → 67 行/992 passed/0 failed/1 ignored（测试全过）；**clippy 101**（`lower.rs` 两处 `loop { match ... }` → clippy 建议 `while let`）；改 `while let`；未跑门。
- precheck 2（05:05:19–05:09:34，≈315.4s）：musl 0/crates 0/lanc 定向 0/**clippy 0**/fmt 0/evidence-counts 0 → 67 行/992 passed/0 failed/1 ignored。
- **官方门尝试 1 通过（2026-12-21 05:14:50–05:26:13，≈683.4s；开跑 HEAD `9e8ef85`（B2-R13 收口；树含 R14 未提交改动；D91 门中修复 AI 只读/待命 → 窗内无提交）**：**exit 0 / 1677 passed / 0 failed / 6 ignored / 144 行 / 683.4s / `QUALITY GATE PASSED` / 门后孤儿 0**；fmt 0、clippy 0、Linux musl 过；QEMU boot smoke + H1 fuzz；`box_field_move` 6、`box_heap` 5、`init_flow` 10、`checks` 383/1 ignored、`array_init` 2、`array_elem_flags` 2、`conformance` 15（完整）、`grammar_contract` 5（69 规则/91 样本/16 决策/05 同步）、`tuple_syntax` 5、`tuple_struct` 2、`real_bench` 5、`nll` 2、`cli` 64、`dap` 107 等；`evidence counts` 门内 `EVIDENCE COUNTS OK`。**P-51**：窗内无提交（`9e8ef85..HEAD` 空）→ 无需 P-51 复跑（门即稳定树）；**最终 1677 = 门 1677 + 0**（R13 1675 + `box_field_move` +2）。**D91 实测**：precheck 2 次（首轮 clippy 修）+ 门 1 次；无门重试/无并发 flake；门 683.4s；一次通过；conformance 完整。
- **P-51**：窗内无提交 → 无需 P-51 复跑（门即稳定树；R14 改动在门快照工作树内）；见上。
- 最终：**1677 = 门 1677 + 0**；**提交**：**`9202055`**（parser + check.rs + lower.rs + `box_field_move.rs` 4→6 + `evidence-counts.json`、R14 证据、P-93、21 §326、22 GAP-03、17 GL-04a、三环 + 状态提交）；CI：R13 `9e8ef85` ci+release success（`2eee22a` 无 runs）；**R14 `9202055` 推送后 pending（B2-R15 回填）**；**门后孤儿 0**。

## 7. 边界（如实）与后续
- **未纳入**：`Box<Vec<T>>` 下标（依赖 `Vec` 非 Copy 元素既有边界与类型推断；未测）；`Box<[T]>` 切片（unsized）；`Box<str>`；`Box<dyn Trait>` 字段自动解引用多层（`Box<dyn Trait>` 方法调用仍一层既有规则）；多级 Box 方法自动解引用（`p.b.method()` 只走既有方法查找，未扩）；`Box<Box<Q>>` 未初始化根字段（R12 全叶遇 Box → 旧行为，边界）；`Box` 内数组**动态下标** move（保守整根；之后用 `p` 报 `E-USE-AFTER-MOVE`；不再用 `p` 时 run 0、不双 free、可能泄漏）；`Box<[T;N]>` 元素的嵌套字段条件 move（如 `p.arr[0].s` 其中元素为结构体）未单独测；`Box` 内 `Vec`/切片遍历、`for` 遍历下条件 move 未测；`&mut Box<Q>` 写字段未单独测；`Box<Vec<T>>`/`Box<HashMap>` 等容器 Box 未测。
- **验证口径**：MIR 守卫/双层 `free` 形状（`drop(_2.b.*.*.s)`、`drop(_2.arr.*[..])`、`free(copy _2.b.*)`+`free(copy _2.b)`、`= const false/true`）+ 两路 `--run` 值断言 + 4 负例诊断 + 回归；未做运行期分配计数（泄漏修复以 MIR 守卫+路径分析+两路 run 为证据）。
- 仍缺（D90 全部 1.0 必做）：GAP-03 动态下标元素移出/未初始化根 Box·Ref 字段/FnMut/FnOnce/`*r` 引用 T/自定义迭代器/OQ-U-07/08/09/线程锁 SMP；GAP-07 `validate`/EFAULT/页表/CR3/32 位 hosted-内核堆/`cap_revoke_all(domain)`/TOCTOU/DMA；GAP-25 H3 连续夜间/Linux 宿主原生全量/多机 RSS/parser 形式等价/liveness worklist（readall 40k 14.9s）；GAP-19/GL-04f 余项（`if let`/`while let`/`let ... else`/元组·结构体模式 match/单元素元组/模式糖/`fmt` 折行）；GL-11c 余项（HashMap 其他键值/`Entry`/`for`/`try_with_capacity`；Box 容器/多级方法；std/async/TLS/threads）；GL-11a/b/d/f–k；GL-08/09/10；手册/dogfood/契约；COMMON-01。
- **GAP-03 仍 🟡（多级 Box/Box 内数组·元组已做；动态下标、未初始化根 Box、FnMut 等余项仍在）；GAP-07/25/30 仍 🟡；GAP-19/GL-04f 仍 🟡；Gate-L 未过、无发布**；诊断码 **102**；测试 **1677**；文法 69/91/16。
