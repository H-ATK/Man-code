# GAP-03 主线新一批 R18/40（2026-12-20）：`Box<T>` 非 Copy 字段访问与部分移动——`b.s` 读/借用、`let s = b.s` 移出、`b.s = new` 覆盖、剩余字段析构 + 外壳 `Free`、`*b = H(..)` 部分移出后剩余析构、借用期间移出/覆盖冲突

> 台账：`docs/l9.5/mainline-40-rounds-2026-12-20.md` R18；用户 2026-12-20 08:14「继续。每轮结束后自动下一轮。直接开40轮」；D90 已批（全部功能不后置）；D91（质量不降提速：本轮 borrow/move/codegen 轮 → 全量门+完整 conformance；门中修复 AI 只读/待命）。
> 前置：R26（`Box<T>` 自动解引用仅可复制纯数据字段；`box_take` 取回整体；`*b` 非 Copy 值移出拒绝）；R7（`*b = new` 写回/旧值析构）；R12（数组元素级 move/drop）；R14（字段级 move/drop）；R16/R17（移动/借用检查基础设施）。
> 诊断码仍 **102**（无新码）；内建名仍 **32** 行（无新内建）。

## 1. 背景（R18 前）

- R26：`Box<T>` 字段访问只允许可复制纯数据字段（`E-UNSUPPORTED`「`Box` 字段访问只支持可复制纯数据字段：`s` 是非 Copy 字段」）：
  - `string_len(b.s)`/`&b.s` 读/借用非 Copy 字段 → 拒绝；
  - `let s = b.s` 移出 → 拒绝（且 move_check R4 `derefs_place` 把所有 Deref 当「借用」→ `E-MOVE-OUT-OF-REF`）；
  - `b.s = new` 覆盖 → 拒绝；
  - 只能 `let h = box_take(b)` 整体取回堆上值（`Box` 外壳一并释放）或 `&*b` 借用。
- 结果：`Box<H>`（H 含 `String`/`Vec`/`Box` 字段）无法按字段取用/替换；`GAP-03「Box 字段部分移动」`缺口（D90：1.0 必做）。

## 2. R18 语义

- **读/借用**：`b.s` 可读/借用（`string_len(b.s)`、`&b.s`、`&b.k`、`&mut b.k`）；Copy 字段照旧。
- **移出**：`let s: String = b.s`（字段级 move，键 `(b, ["*","s"])`）；`b.s` 之后不可再用（`E-USE-AFTER-MOVE`）；`b.k`/`b.t` 等其余字段仍可读/可移出。
- **覆盖**：`b.s = new`（`let mut b`）：旧值未移走 → 先析构旧字段再写新值；已移走 → 不析构旧值（没有旧值），写新值并清 moved 状态。
- **部分移出后 `*b = H(..)`**：只析构**剩余字段**（已移走字段不析构），再整体覆盖 `*b`；之后 `b.s`/`b.t` 为新值；moved 状态清空。
- **作用域末 / 函数参数/返回路径**：部分移出的 `Box` → 剩余字段按逆声明序析构 → 释放外壳（`Rvalue::Free{ptr: copy b}`）；整根已移走（`box_take`）→ 全部跳过；全字段移出 → 仅释放外壳。
- **整体使用/重复移出**：`drop(b)`、`box_take(b)`、`b` 整根传给函数、再次 `b.s` → `E-USE-AFTER-MOVE`；整 `*b` 非 Copy 值移出仍 `E-UNSUPPORTED`（`let h: H = *b` → 提示 `box_take(b)`/字段级移出）。
- **借用**（与 move/写冲突）：
  - `let r = &b.s; let s = b.s` → `E-BORROW-CONFLICT 无法移动 b.*.s：它正被 &b.*.s 借用`；
  - `let r = &*b; let s = b.s` → `无法移动 b.*.s：它正被 &b.* 借用`；
  - `let r = &b.s; b.s = new` → `无法写入 b.*.s：它正被 &b.*.s 借用`；
  - `&b.s` 借用期间写**其他**字段 `b.k = 9` → 允许（路径不重叠）；`&mut b.k` 经 `*r = 9` 写 → 允许。
- **嵌套/容器**：`o.h.s`（结构体含 Box 字段）、`arr[0].s`（`[Box<H>; 2]`）、`b.h`（`Box<O>` 里 `h: Box<H>` 整盒移出后再 `h.s`）、`b.v`（`Vec` 字段移出）全部工作；`bo.h` 移出后 Scope 末外层 `bo` 只析构剩余字段并释放外壳、`h` 自己析构内盒。

## 3. 实现

- **check.rs**：`TyData::Box(inner)` 字段访问直接 `Some(ty)`（不再按 `element_copyable` 拒绝）；字段未知仍 `E-FIELD-UNKNOWN`。
- **lower.rs**：
  - `move_key`：跟踪当前类型；`Deref` 基类型为 `Box` → `"*"` 段（`b.s` → `["*","s"]`、`arr[0].s` → `["#0","*","s"]`、`o.h.s` → `["h","*","s"]`）；`&`/`&mut`/裸指针 Deref 仍退化根（R4 拒绝从借用移出）；
  - `ty_at_field_path`：`"*"` → `Box(inner)` 的 `inner`；`child_segments(Box)` = `["*"]`（初始化合并用）；
  - `emit_field_drops` 新增 `Box` 分支：要求后缀全以 `"*"` 开头 → 剥 `*` 递归 `emit_field_drops(place + Deref{ty: inner}, inner, sub)` → 再 `Rvalue::Free { ptr: Operand::Copy(place), ret: unit_ty }` 释放外壳（写入 unit 临时）；不再整根 `Drop`（避免重复析构已移走字段）；后缀不含 `*` 属异常 → 保守整根 Drop；
  - `drop_old_for_assign`：目标子树**部分**已移出（`*b = H(..)`、`h.s = new` 且 `h.s` 内部有字段移出）→ 计算相对后缀并 `emit_field_drops(target, target_ty, desc)`（只析构剩余字段），随后正常覆盖 + `unmark_place` 清 moved；
  - 其余沿用 R7/R14 的 `mark_place_moved`/`place_path_moved`/`emit_remaining_drops` 通用路径（`let s = b.s` 由 `let`/赋值 RHS 的 `mark_place_moved` 自动标记；`return b.s` 同）。
- **move_check.rs**：
  - `derefs_place(p)` → `derefs_borrowed_place(p, f, types)`：只有 `&`/`&mut`/裸指针（或经它们）的 Deref 才算「借用」；Box 自有堆解引用**不算**（`b.s` 可移出）；`&Outer` 里的 `Box` 字段（`r.b.s`）仍算借用（先经 Ref Deref → 拒绝）；
  - `place_key(p, f, types)` 同步 Box `*` 段（与 lower `move_key` 一致）；`is_moved`/`mark_place_moved`/`unmark_place`/`check_moved`/`check_operand`/`check_place`/`check_part` 增传 `f, types`；
  - `Rvalue::Free` 特殊：操作数为 **Box 根**（`place_value_ty == Box`）时只检查整根/整 `*` 已移走（`dp == k` 或 `k.starts_with(dp)`）——编译器为部分移出后释放外壳生成的 `Free{ptr: copy b}` 在 `b.s` 已移走时是正常状态；其它 `free(p)` 照旧按读检查（`E-USE-AFTER-MOVE`）。
- **borrow/check.rs**：
  - 新增 `box_deref_root(f, types, place)`：首投影为 Deref 且根局部类型是 Box；
  - `map_read_place` 对 Box 根 Deref 无持有者借用事实 → 返回 None（旧行为=跳过）；R18 在 **移动（Use 分支 kind=Mut）** 与 **写（check_write_place）** 两处对 Box 根 Deref 回退为 `make_probe(place)`/`check_move_place` 按 place 路径对照借用（`&b.s` 借用期间移出/覆盖 `b.s` → 冲突；`&*b` 借用期间移出字段 → 冲突）；`check_write_place` 增传 `types`（全部调用点）；
  - **读**（Shared）仍沿用旧跳过：保留 `box_heap`「`&mut *wb` 最后一次使用后读 `*wb`」的既有 NLL 行为（box_heap L147-151）；这是保守性边界（见 §6）。

## 4. 测试

- 新 `crates/lanc/tests/box_field_move.rs` **2 项**（定向 2/2，1.50s）：
  - `box_noncopy_fields_read_move_overwrite_and_drop_rest`：正例 9 组 / 13 个返回码——读非 Copy 字段+Copy 字段；移出 `s` 后 `b.k` 可读；移出全部字段；移出后 `b.s = new`；部分移出后 `*b = H(..)`（新值可读、旧移出值独立）；`o.h.s`（结构体里 Box）+ `o.k`；`arr[0].s`（数组元素 Box）+ 另一元素整盒析构；`bo.h`（Box 里 Box）整盒移出再 `h.s`；`b.v`（Vec 字段）移出 + `b.s` 可读；`take_s(b)`（参数 `return b.s`）。
  - `box_partial_move_rejects_use_after_move_and_borrow_conflicts`：负例 7 项——`b.s` 二次使用、`let s=b.s; drop(b)`、`let s=b.s; box_take(b)`（均 `E-USE-AFTER-MOVE`「`b` 已 move/drop」）；`&b.s` 后移出 `b.s`、`&*b` 后移出 `b.s`、`&b.s` 后覆盖 `b.s`（均 `E-BORROW-CONFLICT` 含 `无法移动/写入 b.*.s` 与借用来源）；整 `*b` 移出非 Copy 仍 `E-UNSUPPORTED`。
- 更新 `crates/lanc/tests/box_heap.rs`：R26 旧负例 `box_field_noncopy_read.man`（`let s = b.s`）与 `box_field_noncopy_write.man`（`b.s = new`）**现为合法** → 从负例表移除；文件头补 R18 说明；**5 项全过**（1.28s）。
- 定向回归：`checks` 383/1 ignored、`move_borrow` 2、`move_out_of_ref` 2、`field_moves` 3、`replace_drop` 3、`array_init` 3、`replace_swap` 3、`partial_init` 2、`init_flow` 3、`for_borrow` 2、`foreach_ownership` 3、`closure_owned_capture` 3、`ref_container_borrow` 2、`enum_drop` 2、`user_ptr` 3、`user_addr_limit_32` 3、`hashmap` 3、`audit_cap` 2、`cap_lifecycle` 3、`box_heap` 5、`box_field_move` 2 全过。

## 5. 回归、precheck、门、P-51、提交（回填）

- **precheck 2（2026-12-20 18:20:29–18:25:35，≈306s；开跑 HEAD `1a50403`（R17 收口补丁；无新代码；修复 AI 窗口 423–462 已收尾待命；D91 门中只读/待命）**：musl 0、crates 0、`--bin lanc` 68、lanc 0、clippy 0、fmt 0 → **72 行 / 944 passed / 0 failed / 1 ignored**（`checks` 383/1 ignored、`conformance` 15、`box_field_move` 2、`box_heap` 5、`for_borrow` 2、`foreach_ownership` 3、`user_ptr` 3、`cli` 64、`test_cmd` 26、`array_init` 3、`init_flow` 3、`move_borrow` 2、`move_out_of_ref` 2、`field_moves` 3、`replace_drop` 3、`replace_swap` 3、`partial_init` 2、`closure_owned_capture` 3、`ref_container_borrow` 2、`enum_drop` 2、`user_addr_limit_32` 3、`hashmap` 3、`audit_cap` 2、`cap_lifecycle` 3 等）。**precheck 1（18:15:03–18:20:14）测试全过（944/0/1）但 clippy=101**：`clippy::unnecessary_lazy_evaluations`——lower.rs `drop_old_for_assign` 里 `self.place_ty(target).unwrap_or_else(|| self.ret)` → 改 `unwrap_or(self.ret)`；`cargo clippy -p l-mir --all-targets -- -D warnings` 复跑过 → precheck 2 全过。
- **官方门尝试 1 通过（2026-12-20 18:25:35–18:39:18，≈823.5s；开跑 HEAD `1a50403`（R17 收口补丁；无新代码；树含 R18 未提交改动；D91 门中修复 AI 只读/待命 → 窗内无提交）**：**exit 0 / 1644 passed / 0 failed / 6 ignored / 138 result 行 / 823.5s / `QUALITY GATE PASSED` / 门后孤儿 0**；fmt 0、clippy 0、Linux musl 过；QEMU boot smoke + H1 fuzz；`checks` 383/1 ignored、`cli` 64、`bin` 68、`dap` 107、`lsp` 8、`fmt` 7、`test_cmd` 26、`conformance` 15（完整：QEMU 五档 15 次 + 随机种子 4 + positive 108/negative 118）、**`box_field_move` 2**、**`box_heap` 5**、`for_borrow` 2、`foreach_ownership` 3、`user_ptr` 3、`array_init` 3、`init_flow` 3、`move_borrow` 2、`move_out_of_ref` 2、`field_moves` 3、`replace_drop` 3、`replace_swap` 3、`partial_init` 2、`closure_owned_capture` 3、`ref_container_borrow` 2、`enum_drop` 2、`user_overlap_addr` 2、`user_bytes_checked` 2、`user_addr_limit_32` 3、`hashmap` 3、`audit_cap` 2、`cap_lifecycle` 3。**P-51**：窗内无提交（修复 AI 窗口 423–462 已收尾待命）→ 无需 P-51 复跑（门即稳定树；R18 改动全在门快照工作树内）→ **最终 1644 = 门 1644 + 0**（R17 1642 + `box_field_move.rs` 2 项；`box_heap.rs` 仍 5 项）。**D91 实测**：precheck 2 次（第 1 次仅 clippy 失败，修 `unwrap_or` 后过）+ 门 1 次；本轮无门重试/无并发 flake。
- **P-51**：窗内无提交 → 无需 P-51 复跑（门即稳定树；R18 改动在门快照工作树内）；见上。
- 测试总数：**门 1644** → **最终 1644**（= 门 1644 + 0；R17 1642 + `box_field_move.rs` 2 项；`box_heap.rs` 仍 5 项）；诊断码 **102**。
- **CI**：R17 `6d39663` ci success + release success、`1a50403` ci success；修复 AI 窗口 423–462 已收尾（项目 320/320、goal 40/40；无新代码）；**R18 推送后 pending（R19 回填）**。
- **提交**：**`dc16b1d`**（13 文件 +802/−270：`check.rs`(hir)、`lower.rs`、`move_check.rs`、`borrow/check.rs`、新 `box_field_move.rs`、`box_heap.rs`、证据、10/17/22/三环/21 §308/P-75）+ 状态提交（HANDOFF/交接/manifest/台账/hash/CI 回填）；**门后孤儿 0**。

## 6. 边界（如实）与后续

- **整 `*b` 非 Copy 值移出仍拒绝**（`let h: H = *b` → `E-UNSUPPORTED`）；要整体取回用 `box_take(b)`（释放外壳）或字段级移出。
- **Box 根的读**沿用旧「map None 跳过」：`&mut *b` 借用期间直接读 `*b`（读而非写/移出）**不报冲突**（既有 NLL 保守行为；`box_heap` 依赖）。Box 字段的**移动/写入**按 R18 新规则对照借用（冲突）。`let r = &*b; b.k`（读字段）不报冲突（共享借用+读）；`&mut *b` 后 `b.k` 读亦不报（同上边界）。
- **部分移出后的整根借用** `let r: &H = &b` 保守按 `E-USE-AFTER-MOVE` 拒绝（`&b.k` 单字段借用允许）；`Box` 字段部分移出 + `for` 遍历/别名更广场景未测。
- **析构顺序**：剩余字段逆声明序 → 外壳 `Free`（与整盒 drop glue「先内后外」一致）；`*b = H(..)` 部分移出后：剩余字段析构 → 覆盖；`b.s = new`：旧字段析构（若未移走）→ 覆盖。
- `#[no_alloc]` 里 Box 参数（含仅部分移出）仍按分配器/`free` 使用拒绝（`E-UNSUPPORTED`；与 Box 析构一致）；`Box<dyn Trait>`/`Box<&T>`/`Box<*const T>`/`Box<Cap>` 等元素限制不变；`box_set` 仍无。
- 仍缺（D90：全部 1.0 必做）：FnMut/FnOnce、循环携带初始化 drop 标志、动态下标元素移出/部分 move、`*r` 引用 T/更广自别名、自定义迭代器/`while let`、非 Copy `x.field =` 经引用写（Box 字段 `b.s = new` 已支持；经 `&mut` 结构体字段写待查）；GAP-07（页表/CR3/`validate`/EFAULT/TOCTOU/DMA/`cap_revoke_all(domain)`、32 位 `String`/`Vec`/`HashMap`/含胖字段聚合）；GAP-25 余项；GL-11c 剩余；GL-04b、GL-11a/b/d/f–k、GL-08/09/10、手册/dogfood/契约、COMMON-01。
- **GAP-03 仍 🟡**；**Gate-L 未过、无发布**；诊断码 **102**；测试数以官方门为准；文档：22 GAP-03、17、三环、10、P-75、台账。
