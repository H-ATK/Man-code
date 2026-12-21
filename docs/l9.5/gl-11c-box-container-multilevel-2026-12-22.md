# GL-11c：`Box<Vec<T>>` / `Box<String>` / `Box<HashMap<i64,i64>>` 多级——`box_new(vec_new())`/`box_new(hashmap_new())`/`box_new(box_new(vec_new()))` 推断（期望类型递归传给实参）、内建接收者自动解引用（`vec_push(b, x)`/`vec_len(b)`/`string_len(b)`/`hashmap_insert(b, k, v)`/`hashmap_get(b, k)` 等走 `*b`）、`Box<HashMap>` 可作 Box 元素；`box_heap.rs` 5→7；测试 1716→1718；H3 仍过

> 台账：**B3** `docs/l9.5/mainline-40-rounds-2026-12-21-b3.md` R4；起点 HEAD `07bb3f02`（B3-R3 收口；工作树 2026-12-22 00:0x）。
> 性质：**GL-11c（系统服务标准库/GAP-30；P1）**——B2 收口边界「`Box<Vec<T>>` 多级方法、`Box<HashMap>`、`for` 迭代、`Entry`、`try_with_capacity`」。B3-R4 起点实测（`--check`）：
> - `let mut b: Box<Vec<i64>> = box_new(vec_new())` → `E-INFER-AMBIGUOUS`（`vec_new()` 拿不到期望元素类型）；
> - `let mut m: Box<HashMap<i64, i64>> = box_new(hashmap_new())` → 同 + `Box<HashMap>` 被 `box_elem_ok` 以「元素不能含引用/裸指针/…」拒绝；
> - `vec_push(b, 1i64)` / `vec_len(b)` / `string_len(s)` / `hashmap_insert(bm, k, v)` → `E-TYPE-MISMATCH`（内建接收者只认裸 `Vec`/`String`/`HashMap`，不认 `Box<…>`）；
> - 显式 `vec_push(*b, 1i64)` / `vec_len(*b)` / `string_len(*b)` 已可用（`*b` 地点检查/降级/借用齐全）——缺的只是**推断**、**Box<HashMap> 元素判据**、**接收者自动解引用**。
> 本轮：① `box_new` 把期望 `Box<E>` 的 `E` 递归传给实参；② `box_elem_ok` 放行 `HashMap`（owned 堆表：drop glue 先 `@__man_drop_hashmap` 再 free 外壳；`box_take` 取回 Map）；③ 内建 `Vec`/`String`/`HashMap` 组接收者自动包一层 `(*arg)`（仅地点表达式、仅 `Box<Vec|String|HashMap>`；后续检查/降级/借用与手写 `*b` 完全相同）。**P1/标准库轮 → D91 全量门 + 完整 conformance**（沿用全量流程）。
> 诊断码仍 **102**（零新码）；内建名仍 **32 行**；**测试 1716 → 1718（+2：`box_heap.rs` 5→7）**；bins 仍 128；文法仍 69/95/17。

## 1. 背景（GL-11c 余项：`Box<Vec<T>>` 多级方法 / `Box<HashMap>`）

- B2 收口（26 章 GL-11c 余项）：`HashMap` 其他键值/`Entry`/`for`/`try_with_capacity`、**`Box<Vec<T>>` 多级方法**、**`Box<HashMap>`**、std/async/TLS/threads、allocator/Region/PlatformSpec。
- 本补齐「Box 容器多级」这一刀：Box 里放 `Vec`/`String`/`HashMap` 后，**建**（`box_new(vec_new())`/`box_new(hashmap_new())`/嵌套 `box_new(box_new(vec_new()))` 的推断）、**用**（容器内建直接吃 `b`，自动 `*b`）、**析构/取回**（drop glue 递归 + `box_take`）三件事打通；`for x in b`（`Box<Vec<T>>`）既有 for-each 已支持（本轮测试覆盖）。
- 未做（明确边界）：`Box<HashMap>` 的 `for` 迭代/`Entry`/其他键值（仍 GL-11c 余项）；`Box<Vec<T>>` 的 `vec_get` 等 owned 元素（`Vec<String>` 的 `vec_get` 既有 `E-UNSUPPORTED` 边界）；方法语法 `.push()`/`.len()`（v1 无内建方法语法，仍用 `vec_push`/`vec_len` 等内建）；多层 `Box<Box<Vec>>` 写（只读 `**bb` 支持，写拒绝）；`Box<dyn Trait>` 等。

## 2. 实现（B3-R4，`crates/l-hir/src/check.rs`）

- **`box_new` 期望类型传播**：`let elem_expected = expected.and_then(|e| match self.types.data(e) { TyData::Box(inner) => Some(*inner), _ => None }); let elem = self.infer(&mut args[0], elem_expected)?;`
  → `let mut b: Box<Vec<i64>> = box_new(vec_new())`（`vec_new` 拿 `Vec<i64>`）、`let mut m: Box<HashMap<i64,i64>> = box_new(hashmap_new())`、`let bb: Box<Box<Vec<i64>>> = box_new(box_new(vec_new()))`（递归）均可推断。
- **`box_elem_ok` 放行 `HashMap`**：`TyData::HashMap { key, value } => box_elem_ok(key) && box_elem_ok(value)`（first cut 键/值 i64 → true；`HashMap` 是**拥有**堆表的值，不是藏借用/别名；`Box<HashMap>` 的 drop glue = `@__man_drop_hashmap`（free 表缓冲）→ free 外壳；`box_take(b)` 取回 Map）。
- **内建接收者自动解引用**（`box_deref_receiver`，在 `Callee::Vec` / `Callee::HashMap` / `Callee::String` 三组入口调用）：
  - 仅当 `args[0]` 是地点表达式（`Local`/`*`/字段/下标）且其类型为 `Box<Vec<_>>` / `Box<String>` / `Box<HashMap<..>>` → 就地包一层 `HirExprKind::Unary { op: Deref, expr: Box::new(old) }`（`ty: None`，交给既有 infer）；
  - 之后一切走既有 `*b` 路径：`place_mutability(*b)`（要求 `let mut b` 才能写）、`vec_push`/`vec_len`/`vec_get`/`vec_clear`/`string_len`/`hashmap_insert`/`hashmap_get`/`hashmap_len`/…、lowering（place `*b`）、借用/move 检查——**lower/emit/borrow/verify 未改**。
  - `for x in b`（`Box<Vec<T>>`）既有 for-each 直接支持（未改）；`vec_push(*b, x)` 显式写法保持可用。
- 未改：`lower.rs`、`l-mir`、`l-borrow`、`l-codegen-llvm`、诊断码/内建名/其他 checker 规则。

## 3. 行为（探针 + 测试；`--run` exit 0）

| 形态（B3-R4 后） | 结果 |
|---|---|
| `let mut b: Box<Vec<i64>> = box_new(vec_new())`；`vec_push(b,1)`/`vec_push(b,2)`；`vec_len(b)`=2；`vec_get(b,1)`=2；`vec_clear(b)`→`vec_len(b)`=0 | 0 |
| `let s: Box<String> = box_new(string_from("ab"))`；`string_len(s)`=2；`str_eq(&*s, "ab")` | 0 |
| `let mut bs: Box<Vec<String>> = box_new(vec_new())`；`vec_push(bs, string_from(..))`×2；`vec_len(bs)`=2 | 0（`vec_get` owned 仍拒——既有边界） |
| `let bb: Box<Box<Vec<i64>>> = box_new(box_new(inner))`；`vec_len(**bb)`=1 | 0（只读多层） |
| `let mut m: Box<HashMap<i64,i64>> = box_new(hashmap_new())`；`hashmap_insert(m,1,2)`/`(3,4)`；`hashmap_len(m)`=2；`hashmap_get(m,1)`=2；`let m2 = box_take(m)`→`hashmap_get(m2,3)`=4 | 0 |
| `let mut b2: Box<Vec<i64>> = box_new(vec_new())`；`for x in b2 { sum = sum + x }` | 0（Box<Vec> for-each） |
| 显式 `vec_push(*ex, 7i64)`/`vec_len(*ex)` | 0（保持可用） |
| 负例：不可变 `let b: Box<Vec<i64>>` 上 `vec_push(b, 1i64)` | `E-TYPE-MISMATCH`「`vec_push` 要修改这个 Vec，第一参必须是可变地点（`let mut v`）」 |
| 负例：`vec_push(b, 1.0f64)`（Box<Vec<i64>>） | `E-TYPE-MISMATCH`「vec_push 的元素需要 `i64`，却得到 `f64`」 |
| 负例：`string_len(b)`（Box<Vec<i64>>） | `E-TYPE-MISMATCH`「string_len 的参数需要 `String`，却得到 `Vec<i64>`」（自动解引用后按 `Vec` 报） |
| 负例：`vec_len(b)`（Box<i64>） | `E-TYPE-MISMATCH`「需要 `Vec<T>`，这里是 `Box<i64>`」（非容器不解引用） |
| 负例：`Box<&i64>` | `E-UNSUPPORTED`「暂不支持元素 `&i64`」（引用元素仍拒） |
| 负例：`let b = box_new(hashmap_new())`（无类型上下文） | `E-INFER-AMBIGUOUS`「无法推断 `HashMap` 的键/值类型」 |
| 负例：不可变 `Box<HashMap>` 上 `hashmap_insert` | `E-TYPE-MISMATCH`「`hashmap_insert` 要修改 HashMap，第一参必须是可变地点（`let mut`）」 |
| 负例：`vec_push(*bb, 1i64)`（`Box<Box<Vec<i64>>>`） | `E-TYPE-MISMATCH`「`vec_push` 要修改这个 Vec，第一参必须是可变地点」（多层写拒绝；只读 `**bb` 支持） |

## 4. 测试（`crates/lanc/tests/box_heap.rs` 5→7；测试 1716→1718；bins 128）

- 新 **`boxed_containers_auto_deref_and_inference`**：`--check`/`--run` 0 + `--emit-ir` 0（正例覆盖 §3 表全部正例：Box<Vec>/Box<String>/Box<Vec<String>>/Box<Box<Vec>>/Box<HashMap>+box_take/Box<Vec> for-each/显式 `*b`）。
- 新 **`boxed_container_boundaries`**：8 负例（§3 表负例：不可变写 Vec/HashMap、元素类型、string_len 对 Box<Vec>、vec_len 对 Box<i64>、`Box<&i64>`、无上下文歧义、多层写）。
- 既有 `box_heap` 5 测试（`box_allocates_*`、`box_element_restrictions_*`、`box_move_borrow_and_write_rules`、`box_owned_elements_*`、`box_owned_element_rules`）全过；回归：crates 6 个全过；`box_heap` 7、`box_field_move` 6、`borrow_soundness` 44、`replace_swap` 4、`const_strings` 17、`for_borrow` 4、`move_borrow` 2、`array_elem_flags` 14、`array_init` 2、`checks` 383/1 ignored、`init_flow` 10、`field_moves` 3、`nll` 2、`enum_drop` 3、`partial_init` 2、`tuple_syntax` 6、`tuple_struct` 2、`real_bench` 5、`closure_owned_capture` 3、`ref_container_borrow` 2、`hashmap` 5、`target32_*`、`cli` 64、`fmt` 7、`test_cmd` 26、`dap` 107 等（70 行/1077 passed/0 failed/1 ignored → 见 §5 回填）。
- `evidence-counts -Update`：bins 128、tests **1722**、ignored 6、cargo-passed **1716**、门预期 **1718** = manifest ✓。

## 5. 测试 / 门 / 提交（回填）
- 测试数：1716 → **1718**；`box_heap.rs` 5→7；诊断码 **102**；内建名 **32 行**；文法 69/95/17；bins 128。
- H3（B3-R4 后；`scripts\stress-h3.ps1 -Scale 1.0`）：10k-fn 2.36s/178.1MB；10k-fields 0.23s/4.7MB；100k-lines 2.56s/252.6MB（预算 10s/2048MB）；200-deep 0.23s exit1；many-blocks-4k 0.92s/66.7MB；H3 STRESS PASSED（硬预算）；readall 40k 约 10.7s（R4 非 perf 轮；R2 后水平）。
- precheck 尝试 1 通过（2026-12-22 00:09:06–00:15:18，≈372.6s；开跑 HEAD `07bb3f02`（B3-R3 收口；修复 AI 窗口 423–462 已收尾、待命；D91 门中只读/待命）+B3-R4；`CARGO_INCREMENTAL=0`）：musl 0、crates 0、lanc 定向 0（70 行/**1077** passed/0 failed/1 ignored：box_heap **7**、box_field_move 6、borrow_soundness 44、replace_swap 4、const_strings 17、for_borrow 4、move_borrow 2、array_elem_flags 14、checks 383/1 ignored、init_flow 10、tuple_syntax 6、dap 107 等；未含 conformance 15）、clippy 0、fmt 0、evidence-counts 0；无重试/无失败。
- **官方门尝试 1 通过（稳定树；2026-12-22 00:15:19–00:26:33，≈674.3s；开跑 HEAD `07bb3f02`（B3-R3 收口；树含 B3-R4 未提交改动；D91 门中修复 AI 只读/待命 → 窗内无提交 `07bb3f02..HEAD` 空）**：**exit 0 / 1718 passed / 0 failed / 6 ignored / 145 行 / 674.3s / `QUALITY GATE PASSED` / 门后孤儿 0**；fmt 0、clippy 0、Linux musl 过；QEMU boot smoke + H1 fuzz；`box_heap` **7**、`box_field_move` 6、`borrow_soundness` 44、`replace_swap` 4、`const_strings` 17、`for_borrow` 4、`move_borrow` 2、`array_elem_flags` 14、`array_init` 2、`checks` 383/1 ignored、`init_flow` 10、`tuple_syntax` 6、`tuple_struct` 2、`real_bench` 5、`conformance` 15（完整）、`grammar_contract` 5、`nll` 2、`cli` 64、`dap` 107 等；`evidence counts` 门内 `EVIDENCE COUNTS OK`。**P-51**：窗内无提交（`07bb3f02..HEAD` 空）→ 无需 P-51 重跑（门即稳定树）；**最终 1718 = 门 1718 + 0**（R3 1716 + `box_heap` +2）。**D91 实测**：precheck 1 次 + 门 1 次；无测试失败/flake；门 674.3s（~11.2min）。
- **P-51**：窗内无提交（`07bb3f02..HEAD` 空）→ 无需 P-51 重跑（门即稳定树）；见上。
- 最终：**1718 = 门 1718 + 0**；**提交**：**`5be20734`**（`crates/l-hir/src/check.rs` box_new 期望传播/`box_elem_ok` 放行 HashMap/`box_deref_receiver` 三组入口 + `crates/lanc/tests/box_heap.rs` 5→7 + `evidence-counts.json`、B3-R4 证据、P-113、21 §346、22 GAP-30、三环 GL-11c、17 L8 std 状态行、B3 台账 + 状态提交）；**门后孤儿 0**；**下一轮 B3-R5 自动开始**。

## 6. 边界（如实）与后续
- **边界**：只对**一层** `Box<Vec<T>>`/`Box<String>`/`Box<HashMap<i64,i64>>` 自动解引用；`Box<Box<Vec>>` 只读 `**b` 支持、写拒绝（`vec_push(*bb, ..)`/`**bb` 报可变地点）；`Box<i64>`/`Box<其他>` 不解引用（`vec_len(Box<i64>)` 报 `Box<i64>`）；`Box<&T>`/`Box<*const T>`/`Box<fn>`/`Box<Cap>`/`Box<Atomic/Shared/..>` 仍 `E-UNSUPPORTED`；`Box<HashMap>` 的 `for` 迭代/`Entry`/其他键值未做（GL-11c 余项）；`Box<Vec<T>>` 的 owned 元素 `vec_get` 仍拒（`Vec<String>` 既有边界）；方法语法 `.push()`/`.len()` 不存在（仍内建函数）；`for` over `Box<HashMap>` 未做；`box_new` 无期望类型时 `vec_new()/hashmap_new()` 仍 `E-INFER-AMBIGUOUS`；自动解引用只对地点表达式（`vec_len(box_new(...))` 不触发）；`Box<HashMap>` 的 `box_take` 后 map 正常析构（run 0 覆盖，未做泄漏计数/valgrind）；未做形式化。
- 仍缺（D90 全部 1.0 必做）：**GL-11c 余项**：HashMap 其他键值（String/owned 值）/`Entry`/`for` 迭代/`try_with_capacity`、`Box<HashMap>` for/Entry、std/async/TLS/threads、allocator/Region/PlatformSpec、`vec_try_with_capacity`/`hashmap_try_with_capacity`；**GAP-03 余项**（FnMut/FnOnce、更广自别名、自定义迭代器、`&mut` match/`if let` 绑定、OQ-U-07/08/09/线程锁 SMP）；**GAP-25 余项**（readall 40k 10.4–10.9s 继续、夜间 `-Hours 8`、Linux 宿主全量、多机/RSS、parser 形式等价、`entry_alloca` 全槽类）；**GAP-07 余项**（`validate`/EFAULT、页表/CR3、32 位 hosted/内核堆、`user_copy_*` 32 位 in-range、`cap_revoke_all(domain)`、TOCTOU/DMA）；**GAP-28 余项**（位域/寄存器布局 OQ-U-05、const 泛型 OQ-U-06、`const fn` 长度位置、枚举内指针、闭包/条件函数指针初值、const 指针/函数指针聚合、`const fn` 内 const 指针、两层以上别名；前向引用余项）；GL-04f/GAP-19 余项；GL-11a/b/d/f–k、GL-08/09/10、手册/dogfood/契约、COMMON-01。
- **GL-11c/GAP-30 仍 🟡**（本轮补 Box 容器多级；HashMap 迭代/Entry/其他键值/`try_with_capacity`/std/async/TLS/threads 仍在）；GAP-03、GAP-25、GAP-07、GAP-28、GAP-19/GL-04f 仍 🟡；Gate-L 未过、无发布；诊断码 **102**；测试 **1718**；文法 69/95/17；bins 128。
- **落点/经验**：① Box 容器多级的「用」侧其实早已通——**显式 `vec_push(*b, x)`/`vec_len(*b)`/`string_len(*b)` 本来就能过**（`*b` 地点/可变性/降级/借用都齐），缺的只是**接收者自动解引用**（checker 把 `b` 包成 `*b`）与**推断**（`box_new` 把 `Box<E>` 的 `E` 传给实参）——改动集中在 check.rs，lower/emit/borrow 零改动；② `Box<HashMap>` 只卡在 `box_elem_ok`（HashMap 是 owned 堆表，不是藏借用；drop glue 通用递归 `Box(elem)` 已先 `elem` 后 free 外壳）——放行并递归键/值判据即可；③ 自动解引用**只对地点表达式**做（避免对 `box_new(..)` 等临时表达式误包 `*`）且**只包一层**（多层写语义/可变性另论——`place_mutability` 对 `*b` 的 Box 规则只支持 Local 绑定）；④ 负例用 `string_len(Box<Vec>)` 断言「自动解引用后按 `Vec` 报错」把「确实解了一层」钉住；`vec_len(Box<i64>)` 断言「非容器不解引用」；⑤ `box_new(vec_new())` 推断是「期望类型向下传」的经典问题——把 `expected` 里 `Box` 的元素剥给实参即可，递归自然支持 `Box<Box<Vec>>`。

## 7. 备注（同轮未做/回退）
- 本轮未尝试回退项；`Box<HashMap>` 的 `for`/`Entry`、`try_with_capacity`、`Box<Vec>` 的 owned 元素取回留后续轮；`for x in b`（Box<Vec>）为既有能力，仅补测试。
