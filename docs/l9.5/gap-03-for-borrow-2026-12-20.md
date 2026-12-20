# GAP-03 主线新一批 R17/40（2026-12-20）：for 借用遍历——`&Vec`/`&mut Vec`/`&arr`/`&mut arr`/`&[T]`/`&mut [T]` 元素引用（非 Copy 可读/可改；容器借用冲突 + 循环出口释放；Copy 兼容旧复制）

> 台账：`docs/l9.5/mainline-40-rounds-2026-12-20.md` R17；用户 2026-12-20 08:14「继续。每轮结束后自动下一轮。直接开40轮」；D90 已批（全部功能不后置）；D91（质量不降提速：本轮 borrow/loop lowering 轮 → 全量门+完整 conformance；门中修复 AI 只读/待命）。
> 前置：R15（上一批）for-each 非 Copy 元素一律拒绝（`E-UNSUPPORTED`；owned 元素用 `for i in 0..len`）；R6/R5 引用入聚合/容器借用跟踪；R4 禁止从引用移出；R12 数组元素级 move/drop；R7 赋值旧值析构；R8/R9 循环初始化。
> 诊断码仍 **102**（无新码）；内建名仍 **32** 行（无新内建）。

## 1. 背景（R17 前）

- `for x in xs`（v1 D63）语义是**元素复制**、容器不消费：
  - `&[T;N]`/`&[T]`：Copy 元素可用（x: T）；**非 Copy 元素一律 `E-UNSUPPORTED`**（R15）；
  - `Vec<T>` 值遍历：Copy 元素可用；非 Copy 拒绝；**`&Vec<T>`/`&mut Vec<T>` 直接报「只能遍历切片、数组或 `Vec<T>`」**；
  - `&mut [T;N]`/`&mut [T]`：Copy 元素也被当复制（x: T；无元素修改通道）；非 Copy 拒绝。
- 结果：`Vec<String>`/`[String; N]`/`&[String]` 无法用 `for` 读取；无法 `for x in &mut v { *x = ... }` 改元素；与 Rust/用户预期不符，属 GAP-03「for 借用（`&Vec`/`&mut Vec` 元素引用）」缺口（D90：1.0 必做）。

## 2. R17 语义（check.rs `ForEach` ↔ lower.rs `for_each_mode` 严格一致）

| 迭代表达式 | 元素 Copy | 元素非 Copy |
|---|---|---|
| `v`（`Vec<T>` 值）/ `arr` / 切片值 | x: `T`（复制；**旧语义不变**） | `E-UNSUPPORTED`（值遍历不消费容器；提示 `for x in &v`/`&mut v`） |
| `&v`（`&Vec<T>`） | x: `&T` | x: `&T` |
| `&mut v`（`&mut Vec<T>`） | x: `&mut T` | x: `&mut T` |
| `&arr` / `&[T]`（`&[T;N]`/`&[T]`） | x: `T`（**旧复制语义兼容**） | x: `&T` |
| `&mut arr` / `&mut [T]` | x: `T`（**旧复制语义兼容**：既有 `for x in &mut a2 { if x == 2 { continue } }`） | x: `&mut T` |

- **Vec 引用**（`&v`/`&mut v`）是新形态 → 恒为元素引用（含 Copy 元素，`for x in &vi { s = s + *x }`）。
- **数组/切片引用**保留旧的 Copy 复制语义（兼容 checks.rs/foreach_ownership.rs 既有程序）；仅非 Copy 元素变为引用（`&T`/`&mut T`）。
- 值遍历（`for x in v`/`for x in arr`）非 Copy 仍拒绝（不引入“消费容器”语义；`Vec` 不消费承诺不变）。

## 3. 实现

- **check.rs `ForEach`**：按 `iter_ty` 判定模式 `mode: 0=复制 / 1=共享引用 / 2=可变引用`（`&Vec`→1、`&mut Vec`→2；`&`/`&mut` 数组/切片：Copy→0、非 Copy→1/2）；绑定 `x` 类型 `T`/`&T`/`&mut T`（`types.reference` 登记）；值遍历非 Copy 仍 `E-UNSUPPORTED`（文案保留「`X` 不是 Copy」「for-each 是元素复制」，help 改为提示 `for x in &v`/`&mut v`）。
- **l-types**：新增只读 `TypeTable::existing_reference(mutable, inner) -> Option<TyId>`——降级期 `TypeTable` 只读（`lower_with_opts` 冻结），lower 只能查 checker 已登记的 `&T`/`&mut T`。
- **lower.rs**：
  - `for_each_mode`（与 check 同规则）+ 本地 `for_each_elem_copyable`（复刻 check 的 `element_copyable`：Copy/纯数据 struct/enum/数组/元组，`CriticalSection` 除外）；
  - 索引式遍历支持 `&Vec<T>`（`vec_inner`）：len = `VecLen(copy *it)`；元素地点 = `it → Deref(Vec) → Field(ptr@0) → Deref → Index(i)`；数组引用沿用 `it → Deref(array) → Index`；切片引用沿用胖指针路径；
  - 借用模式（mode≠0）：x 在循环体作用域内每轮新建 `<for-elem-ref>`（`new_local`；`enter_loop_body` 后创建、`end_scope`/break/continue 释放）并 `x = Rvalue::Ref { place: elem_place, mutable: mode==2, ty: ref_ty }`；Copy 模式路径保持不变（`<for-elem>` 预建 + 元素复制）；
  - **迭代器临时命名 `<for-iter>`（非 `tmp`）**：借用检查对 `tmp` 持有者按**语句**释放（l-borrow L575）——若沿用 `tmp`，循环内改/移容器不会被拒绝（悬垂）；命名后借用活到循环出口；
  - 循环出口 `after` 块对借用模式 `StorageDead(<for-iter>)`（并置 live=false）→ **循环后容器可继续使用/修改**；Copy 模式迭代器临时保持旧行为；
  - `&mut` 下 `*x = new` 走既有引用写回/旧值析构（R7）；`continue`/`break` 经 released scope 释放 x 的 StorageDead。
- **借用检查语义（实测）**：
  - `for x in &v { vec_push(v, ..) }` → `E-BORROW-CONFLICT 无法写入 v：它正被 &v 借用`；
  - `for x in &mut v { vec_push(v, ..) }` → `无法写入 v：它正被 &mut v 借用`；
  - `for x in &mut v { vec_len(v) }` → `无法读取 v：它正被 &mut v 借用`（`&mut` 借用期间读容器也拒绝；Rust 同语义）；
  - `for x in &arr { arr[1] = .. }` / `for x in &mut arr { arr[1] = .. }`（非 Copy 元素）→ 冲突；
  - 嵌套 `for x in &mut v { for y in &v { .. } }` → ``&mut v` 与 `&v` 冲突`；
  - 循环后 `vec_push(v, ..)`/`vec_len(v)` 正常（借用已释放）；嵌套共享 `&v` 内再 `&v` 合法。

## 4. 测试

- 新 `crates/lanc/tests/for_borrow.rs` **2 项**（定向 2/2，1.24s）：
  - `for_borrow_reads_and_mutates_by_element_reference`：正例（10 组）——`&Vec<String>`（`string_len(*x)`）+ 循环后 `vec_push`；`&Vec<i64>`（`*x`）；`&mut Vec<i64>`（`*x = *x*10` + `continue`）+ `vi[0]/vi[1]` 断言；`&mut Vec<String>`（`*x = new` 析构旧值 + `string_len(*x)`）；`&arr` String；`&mut arr` String；`&[String]`/`&mut [String]` 参数（`sum_slice`/`bump_slice`）；`&Vec<P>` 字段 `x.k`/`x.s` 与 `&mut Vec<P>` `*x = P(..)`；Copy 兼容 `&arr`/`&mut arr`（x: i64）；嵌套共享 `&v` 内 `&v` + 之后 `vec_push(vi, ..)`；
  - `for_borrow_rejects_container_mutation_and_value_non_copy`：负例 8 项——`&v`+`vec_push`、`&mut v`+`vec_push`、`&mut v`+`vec_len`、`&mut arr`+`arr[1]=..`、`&arr`+`arr[1]=..`、嵌套 `&mut v`+`&v`（均 `E-BORROW-CONFLICT` 含具体文案）；值遍历 `Vec<String>`/`[String;2]` 仍 `E-UNSUPPORTED`（含 `改为借用遍历：`for x in &v``）。
- 更新 `crates/lanc/tests/foreach_ownership.rs`：R15 负例中 `slice_string_read`（`for s in xs`，`xs: &[String]`）与 `ref_array_string_read`（`xs: &[String;2]`）**现为借用遍历正例** → 从负例表移除（负例保 6 项值遍历形态：`Vec<String>`/`[String;2]`/`drop` 变体/`Vec<Vec<i64>>`/`Vec<Pair>`）；文件头补 R17 说明；3 项全过（1.32s）。值遍历负例仍断言「`X` 不是 Copy」「for-each 是元素复制」。
- 定向回归：`checks` 383/1 ignored、`conformance` 15（完整）、`move_borrow` 2、`array_init` 3、`init_flow` 2、`closure_owned_capture` 3、`ref_container_borrow` 2、`enum_drop` 2、`for_borrow` 2、`foreach_ownership` 3 全过。

## 5. 回归、precheck、门、P-51、提交（回填）

- **precheck 2（2026-12-20 17:44:55–17:50:10，≈315s；开跑 HEAD `686b3b0`（修复 AI 458–462 观察 + 新窗口 423–462 收尾 + R16 收口核对；无新代码；修复 AI goal 40/40 已收尾；D91 门中只读/待命）**：musl 0、crates 0、`--bin lanc` 68、lanc 0、clippy 0、fmt 0 → **71 行 / 942 passed / 0 failed / 1 ignored**（`checks` 383/1 ignored、`conformance` 15、`for_borrow` 2、`foreach_ownership` 3、`user_ptr` 3、`cli` 64、`test_cmd` 26、`array_init` 3、`init_flow` 2、`closure_owned_capture` 3、`ref_container_borrow` 2、`enum_drop` 2、`move_borrow` 2、`user_addr_limit_32` 3 等）。**precheck 1（17:39:13–17:44:29）失败 1 项**：`user_ptr::user_ptr_deref_index_and_type_rules` 断言旧文案「只能遍历切片、数组或 `Vec<T>`」；R17 的 `for` 非法迭代错误消息改写后不再含该子串 → 改为保留旧子串「`for x in xs` 只能遍历切片、数组或 `Vec<T>`（以及它们的引用 `&v`/`&mut v`/`&arr`/`&mut arr`/`&[T]`）」；`user_ptr` 3/3、`for_borrow` 2/2 复跑过 → precheck 2 全过。
- **官方门尝试 1 通过（2026-12-20 17:50:10–18:01:33，≈682.8s；开跑 HEAD `686b3b0`（修复 AI 458–462 观察 + 新窗口 423–462 收尾 + R16 收口核对；树含 R17 未提交改动；D91 门中修复 AI 只读/待命 → 窗内无提交）**：**exit 0 / 1642 passed / 0 failed / 6 ignored / 137 result 行 / 682.8s / `QUALITY GATE PASSED` / 门后孤儿 0**；fmt 0、clippy 0、Linux musl 过；QEMU boot smoke + H1 fuzz；`checks` 383/1 ignored、`cli` 64、`bin` 68、`dap` 107、`lsp` 8、`fmt` 7、`test_cmd` 26、`conformance` 15（完整：QEMU 五档 15 次 + 随机种子 4 + positive 108/negative 118）、**`for_borrow` 2**、**`foreach_ownership` 3**、`user_ptr` 3、`array_init` 3、`user_overlap_addr` 2、`user_bytes_checked` 2、`user_addr_limit_32` 3、`replace_swap` 2、`partial_init` 2、`init_flow` 2、`field_moves` 3、`const_static_repair` 5。**P-51**：窗内无提交（修复 AI goal 40/40 已收尾待命）→ 无需 P-51 复跑（门即稳定树；R17 改动全在门快照工作树内）→ **最终 1642 = 门 1642 + 0**（R16 1640 + `for_borrow.rs` 2 项；`foreach_ownership.rs` 负例 8→6、测试数不变 3）。**D91 实测**：precheck 2 次（第 1 次 1 项测试消息兼容失败，修正后过）+ 门 1 次；本轮无门重试/无并发 flake。
- **P-51**：窗内无提交 → 无需 P-51 复跑（门即稳定树；R17 改动在门快照工作树内）；见上。
- 测试总数：**门 1642** → **最终 1642**（= 门 1642 + 0；R16 1640 + `for_borrow.rs` 2 项；`foreach_ownership.rs` 负例 8→6、测试数不变 3）；诊断码 **102**。
- **CI**：R16 `ad47ba0` ci success + release success；`686b3b0`（修复 AI 458–462 观察 + 窗口 423–462 收尾）写稿时 pending；修复 AI 窗口 423–462 已收尾（项目 320/320、goal 40/40；无新代码）；**R17 推送后 pending（R18 回填）**。
- **提交**：**`4daad20`**（12 文件 +726/−80：`check.rs`/`lower.rs`/`l-types/lib.rs`、新 `for_borrow.rs`、`foreach_ownership.rs`、证据、10/17/22/三环/21 §307/P-74）+ 状态提交（HANDOFF/交接/manifest/台账/hash/CI 回填）；**门后孤儿 0**。

## 6. 边界（如实）与后续

- **Copy 元素的 `&arr`/`&mut arr`/`&[T]`/`&mut [T]` 仍是复制**（x: T）——为兼容既有程序；经 x 不能改数组（要改数组用 `for i in 0..len` 或非 Copy 元素/`&mut Vec`）。Vec 引用无旧语义 → 恒为引用。
- **值遍历非 Copy 仍不支持**（`for x in v` 不消费容器）；`for x in &v`/`&mut v` 是推荐写法。
- 借用是**容器级**：循环体内不能改/移/读（`&mut`）整个容器；非 Copy 元素引用 `x.field = ..`（字段级写，非 `*x = new` 整体写）**未验证**；动态下标别名/切片借用更广场景仍属 GAP-03 其他项。
- 未实现：自定义迭代器/`Iterator`/`while let`/`for` 多元素模式/带下标 for（`for (i, x)`）；`for` 引用迭代借用到临时（`for x in &make_vec()` 临时生命周期）未测；`Vec` 之外容器（HashMap/数组切片组合）未做。
- 仍缺（D90：全部 1.0 必做）：FnMut/FnOnce、`Box` 字段部分移动、循环携带初始化 drop 标志、动态下标元素移出/部分 move、`*r` 引用 T/更广自别名、元组源语法、线程/锁/SMP/litmus、OQ-U-07/08/09；GAP-07（页表/CR3/`validate`/EFAULT/TOCTOU/DMA/`cap_revoke_all(domain)`、32 位 String/Vec/HashMap/含胖字段聚合）；GAP-25 余项；GL-11c 剩余；GL-04b、GL-11a/b/d、GL-11f–k、GL-08/09/10、手册/dogfood/契约、COMMON-01。
- **GAP-03 仍 🟡**；**Gate-L 未过、无发布**；诊断码 **102**；测试数以官方门为准；文档：22 GAP-03、17、三环、10、P-74、台账。
