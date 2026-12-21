# GL-11c 系统服务 std：**Box 链自动解引用 for-each**——`for x in b`（b: `Box<Vec<T>>`/`Box<[T;N]>`/`Box<Box<...>>`，元素复制、仅 Copy、**不消费 Box**）、`for x in &b`/`&mut b`（`&Box<Vec<T>>` → x: `&T`/`&mut T`；`&Box<[T;N]>` Copy → 复制（兼容），非 Copy → `&T`/`&mut T`）、`for (a,b) in b` 元组解构；循环内写 `*b`/移 `b` → `E-BORROW-CONFLICT`；循环出口释放借用；`for_borrow.rs` 2→4；测试 1692→1694；H3 仍过

> 台账：**B2** `docs/l9.5/mainline-40-rounds-2026-12-20-b2.md` R24；起点 HEAD `79a2336`（B2-R23 收口）。
> 性质：**GL-11c（GAP-30）Box/容器人体工程学**——续 R14/R18/R21/R23：`Box<T>` 自动解引用已覆盖字段/下标/多级 Box/数组嵌套；**for-each 尚不支持 Box 链**（`for x in b`/`&b`/`&mut b` 均 `E-UNSUPPORTED`；只能显式 `for x in *b`/`&*b`）。本轮把 **Box 链自动解引用** 接入 for-each（checker + lower；借用遍历语义与现有 `&Vec`/`&[T;N]` 一致）。**借用轮 → D91 全量门 + 完整 conformance**。
> 诊断码仍 **102**（零新码）；内建名仍 **32 行**；**测试 1692 → 1694（+2：`for_borrow.rs` 2→4）**；bins 仍 128；文法仍 69/95/17。

## 1. 背景（GL-11c / GAP-03 边界 → R24）

- 现状实测（R23 收口后）：
  - `let b: Box<Vec<i64>> = box_new(v)`；`for x in b { … }` → `E-UNSUPPORTED`「`for x in xs` 只能遍历切片、数组或 `Vec<T>`…」；
  - `for x in &b`/`for x in &mut b`（b: `Box<Vec<T>>`、`Box<[T;N]>`）同拒；
  - `for x in *b` / `for x in &*b` **可**（显式解引用；已支持）——但需用户手写 `*`/`&*`，且多级 Box（`Box<Box<Vec<T>>>`）需 `**b`/`&**b`；
  - `Box<Vec<T>>` 的 `b[0]` 下标（R14/R18 自动解引用）、`*b` 读写/方法均可用；`Box<HashMap>` 仍不支持（元素含引用/裸指针等约束，非本轮范围）。
- R24：让 **for-each 自动剥 Box 链**（值/引用内），按剥壳后的基础容器（`Vec`/`[T;N]`/切片）套用既有遍历规则；`for x in b` 与 `Vec` 值遍历一致（元素复制、仅 Copy、**不消费 Box**）；`&b`/`&mut b` 沿用借用遍历（`&Box<Vec>` → `&T`/`&mut T`；`&Box<[T;N]>` Copy → 复制，非 Copy → `&T`/`&mut T`）。显式 `*b`/`&*b` 保持原语义。

## 2. 设计（B2-R24）

- **Checker**（`crates/l-hir/src/check.rs` `HirStmt::ForEach`）：先剥外层 Box 链 → 若为 `Ref{mutable, inner}` 记录 `is_ref/mutable` 并剥引用内 Box 链 → 基础类型按原规则：
  - `Vec(e)`/`Slice(e)`/`Array{elem:e}` → `elem`；`is_ref` 时：Vec → 1/2（`&T`/`&mut T`）；Array/Slice → Copy ? 0 : (mutable ? 2 : 1)；值（含 Box 值链）→ 0。
  - 非 Copy 值遍历错误消息保留并更新 help：提示 `for x in &v`/`&mut v`、**`for x in &b`/`&mut b`（Box 链）**；`for x in xs` 错误消息/help 补 Box 链形态。
- **Lowering**（`crates/l-mir/src/lower.rs`）：
  - 新 helper `for_each_unwrap_box(types, iter_ty) -> (is_ref, mutable, base)`：剥外层 Box 链；Ref → 剥内层 Box 链；返回基础类型。
  - `for_each_mode` 改用 helper（`&Box<Vec<T>>` → 1/2；`&Box<[T;N]>` Copy→0 否则 1/2；值 Box 链 → 0）。
  - `lower_for_each` 的 `needs_indexed` 改用 helper：剥壳后 `Array`/`Vec` 走索引式（`Box<Vec<T>>`/`Box<[T;N]>`/`&Box<...>` 不再落胖指针路径）；切片仍走旧胖指针路径。
  - `lower_for_each_indexed`：收集从 iter 到基础容器的 **Deref 目标类型序列 `derefs`**：外层 Box 链 → 可选 Ref → 引用内 Box 链；基础 `Vec`/`Array`。例：`Box<Vec<T>>` → `[Vec]`；`&Box<Vec<T>>` → `[Box<Vec<T>>, Vec]`；`Box<[T;N]>` → `[[T;N]]`；`&Box<[T;N]>` → `[Box<[T;N]>, [T;N]]`；`&Vec<T>` → `[Vec]`；`&[T;N]` → `[[T;N]]`；值 `Vec`/`Array` → `[]`。
    * **迭代器地点**：值（`!is_ref`，含 Box 值链）用 `try_place(iter)`（不移动/不消费；失败回退临时）；引用用 `<for-iter>` 临时（借用活到循环出口，同 R17）。
    * **Vec 地点** `vec_place` = `it` 沿 `derefs` 全部 Deref 到 Vec；`VecLen` 与 mode 0 的 `VecGet` 用它；数组 `len` 仍常量。
    * **元素地点** = `it` 沿 `derefs` →（Vec：`Field(ptr)` → `Deref(elem)`）→ `Index(idx)`；mode 1/2 在元素地点取 `&elem`/`&mut elem`，mode 0 对 Vec 用 `VecGet`、对数组用 `Use(elem_place)`。
    * 循环出口：`mode != 0 && it.projections.is_empty()` → `StorageDead(<for-iter>)` 释放借用（同 R17；`&b` 后 b 可再用/可移）。
  - 显式 `*b`/`&*b` 走既有路径（不经过新 helper 的值/引用形态时行为不变）。
- **未改**：`for_each_elem_copyable`、元素复制/元组解构去糖（R13）、借用检查（对 `&b`/`&mut b` 的写 `*b` 与移 `b` 已由既有借用规则报 `E-BORROW-CONFLICT`，见验证）、codegen/ABI/MIR 结构；无新诊断码/内建名。

## 3. 行为（探针 + 测试；两路 `--run` exit 0）
| 形态 | 结果 |
|---|---|
| `let mut b: Box<Vec<i64>>`；`for x in b { n += x }`（值遍历，Copy）→ 循环后 `vec_len(*b)`/`vec_push(*b, 5)`/`for x in &b`/移 `b` | run 0（元素复制、**不消费 b**；循环后可 push；`for x in &b` 得 `&i64` 用 `*x`；`let c = b` 移走 b 允许） |
| `for x in &b`（`Box<Vec<i64>>`） | run 0（x: `&i64`；`*x` 可读） |
| `for x in &mut b`（`Box<Vec<i64>>`）；`*x = 9` | run 0（x: `&mut i64`；写回生效） |
| `for x in b`（`Box<[i64;3]>`） | run 0（元素复制；Box 不消费） |
| `for x in b`（`Box<Vec<(i64,i64)>>`）；`for (a,c) in b` | run 0（元组解构；10） |
| `for x in bb`（`Box<Box<Vec<i64>>>`） | run 0（多级 Box 自动解引用；3） |
| `for x in &b`（`Box<Vec<String>>`）；`for x in &mut b { *x = string_from("zz") }`；`for x in &b2`（`Box<Box<Vec<String>>>`） | run 0（`&String` 读/`&mut String` 写；多级 Box 借用；5+4+4） |
| `for x in &mut b`（`Box<[String;2]>`）；再 `for x in &b` 求和 | run 0（非 Copy 数组引用经 Box：`&mut String`/`&String`） |
| `for x in &b`（`Box<Vec<i64>>`）循环内 `let c: Box<Vec<i64>> = b` | `E-BORROW-CONFLICT`「无法移动 `b`：它正被 `&b` 借用」 |
| `for x in &b`（`let mut b`）循环内 `vec_push(*b, 5)` | `E-BORROW-CONFLICT`「无法写入 `b.*`：它正被 `&b` 借用」 |
| `for x in &mut b` 循环内 `vec_push(*b, 5)` | `E-BORROW-CONFLICT`「无法写入 `b.*`：它正被 `&mut b` 借用」 |
| `for x in b`（`Box<Vec<String>>`）/`Box<[String;2]>`/`Box<Box<Vec<String>>>` | `E-UNSUPPORTED`「值遍历是元素复制，元素类型 `String` 不是 Copy…」（help 提示 `&b`/`&mut b`） |
| `for x in b`（`Box<String>`） | `E-UNSUPPORTED`（只能遍历切片/数组/Vec/Box 链） |
| `for x in *b`（`Box<Vec<String>>`，显式解引用值遍历） | `E-UNSUPPORTED`（非 Copy；原有语义） |

## 4. 测试（`for_borrow.rs` 2→4；测试 1692→1694；bins 128）
- **`box_chain_for_each_value_and_borrow`**：`sum_box_vec`（值遍历 + 循环后 `vec_len`/`vec_push`/`&b` 再遍历 + 移 `b` 给 `c`；`n+m+k-24`）、`mut_box_vec`（`&mut b` 写 9）、`box_arr_value`（`Box<[i64;3]>` 值 6）、`box_tuple_value`（`for (a,c) in b`，10）、`box_box_vec_value`（`Box<Box<Vec<i64>>>`，3）、`string_boxes`（`&b` 读 5 + `&mut b` 改写为 "zz" 后 `&b` 读 4 + `&b2` 多级 Box 读 4 → 13）、`string_arr_box`（`&mut b`/`&b` 非 Copy 数组 4）；`main` 7 路断言 + `--run` exit 0；`--emit-mir`：`ptr.*[` ≥4、`ref mut ` ≥2、`vec_len(copy ` 存在。
- **`box_chain_for_each_boundaries`**：8 负例——3 类 Box 值遍历非 Copy（`Box<Vec<String>>`/`Box<[String;2]>`/`Box<Box<Vec<String>>>`）、`Box<String>` 不可遍历、`&b` 期间移 `b`、`&b`/`&mut b` 期间 `vec_push(*b, …)`、`for x in *b` 非 Copy → 诊断码/文本断言。
- 头注释更新（R24 交付/规则/边界）；回归见台账。

## 5. 性能/H3（B2-R24 后）
`scripts\stress-h3.ps1 -Scale 1.0`（2026-12-21 13:00）：10k-fn 2.01s/188.1MB；10k-fields 0.24s/4.7MB；**100k-lines 2.17s/252.0MB**（预算 10s/2048MB）；200-deep 0.24s exit1；many-blocks-4k 0.75s/65.7MB；test 5.46s；**H3 STRESS PASSED**（硬预算下）；H3 用例无 Box for-each（只影响 checker/lower 的 for-each 形态分析，不改热路径/生成代码形状）；100k 行 R23 2.30→2.17s（噪声内）；readall 40k 不受影响（R7 边界 ~14.9s）。

## 6. precheck、门、提交（回填）
- 测试数：1692 → **1694**；诊断码 **102**；内建名 **32 行**；文法 69/95/17。
- precheck 尝试 2 通过（2026-12-21 13:09:50–13:16:57，≈427.3s；开跑 HEAD `79a2336`（B2-R23 收口；修复 AI 窗口 423–462 已收尾；D91 门中只读/待命）+R24）：musl 0、crates 0、lanc 定向 0（68 行/**1009** passed/0 failed/1 ignored：`for_borrow` **4**、`array_elem_flags` 14、`const_strings` 2、`checks` 383/1 ignored、`box_field_move` 6、`init_flow` 10、`tuple_syntax` 6 等；未含 conformance 15）、**clippy 0**、fmt 0、evidence-counts 0；尝试 1（13:03:41–13:09:11，≈329.8s）clippy 101「this loop could be written as a `while let` loop」×2（`check.rs` ForEach Box 剥壳循环）→ 改 `while let TyData::Box(inner) = …`；复验时另见 `lower.rs` 同型 4 处（`for_each_unwrap_box`/`lower_for_each_indexed`）→ 一并改 `while let`；修后复验 clippy 0（7 crate `--all-targets -D warnings`）、fmt 0、`for_borrow` 4 过；重跑 precheck 2 一次通过，无测试失败。
- **官方门尝试 1 通过（稳定树；2026-12-21 13:16:57–13:36:20，≈1162.7s；开跑 HEAD `79a2336`（B2-R23 收口；树含 R24 未提交改动；D91 门中修复 AI 只读/待命 → 窗内无提交 `79a2336..HEAD` 空）**：**exit 0 / 1694 passed / 0 failed / 6 ignored / 145 行 / 1162.7s / `QUALITY GATE PASSED` / 门后孤儿 0**；fmt 0、clippy 0、Linux musl 过；QEMU boot smoke + H1 fuzz；`for_borrow` 4、`array_elem_flags` 14、`const_strings` 2、`array_init` 2、`checks` 383/1 ignored、`box_field_move` 6、`box_heap` 5、`init_flow` 10、`tuple_syntax` 6、`tuple_struct` 2、`real_bench` 5、`conformance` 15（完整）、`grammar_contract` 5、`nll` 2、`cli` 64、`dap` 107 等；`evidence counts` 门内 `EVIDENCE COUNTS OK`。**P-51**：窗内无提交（`79a2336..HEAD` 空）→ 无需 P-51 重跑（门即稳定树）；**最终 1694 = 门 1694 + 0**（R23 1692 + `for_borrow` +2）。**D91 实测**：precheck 2 次（第 1 次 clippy 101 → 修 while-let 6 处；第 2 次通过）+ 门 1 次；无测试失败/flake；门 1162.7s（本轮负载偏高 ~19min）。
- **P-51**：窗内无提交（`79a2336..HEAD` 空）→ 无需 P-51 重跑（门即稳定树）；见上。
- 最终：**1694 = 门 1694 + 0**；**提交**：**`0fba8dc`**（`check.rs` + `lower.rs` Box for-each + `for_borrow.rs` 2→4 + `evidence-counts.json`、R24 证据、P-103、21 §336、22 GAP-30、17 GL-11c、三环 GL-11c + 状态提交）；**门后孤儿 0**；**下一轮 B2-R25 自动开始**；CI：R23 `79a2336` ci+release success（`d9bc7d5` 无 runs）；R24 `0fba8dc` 推送后 pending（B2-R25 回填）。

## 7. 边界（如实）与后续
- **边界**：`Box<HashMap>`/`Box<Vec<...>>` 之外的非容器 Box（`Box<String>`/`Box<Struct>`）不可遍历（非切片/数组/Vec）；`Box<[T]>`（未定长切片）本身不支持（Box 元素约束）；`&Box<Vec<T>>` 借用期间 `vec_len(*b)` 只读也被 `&mut` 借用拒绝（Rust 同语义；`&b` 下 `vec_len(*b)` 只读允许）；`&b`/`&mut b` 下 `vec_push(*b, …)` 拒绝（`E-BORROW-CONFLICT`）；value 遍历 Box 不消费（与 `Vec` 值遍历一致，不是 Rust 的 `into_iter` 语义）；`&b` 下元素为 `&T`（Vec 引用语义，不是数组 Copy 复制）；`Box<Vec<T>>` 元素 Copy 才可值遍历（非 Copy 提示 `&b`/`&mut b`）；切片胖指针仍走原路径（`&Box<[T]>` 不适用）；`for x in b` 中 `b` 是临时表达式（如 `for x in box_new(v)`）时按值临时处理（未单测）；`Box<Vec<T>>` 的 `for (a,b)` 元组解构已测（Copy 元组）；动态下标/嵌套数组与 Box for-each 组合未测；`&mut b` 下改元素为整值写 `*x = …` 已测，`x.field = ..` 未验证；未做形式化 move/borrow 等价。
- 仍缺（D90 全部 1.0 必做）：GL-11c 余项（HashMap 其他键值/`Entry`/`for`/`try_with_capacity`、`Box<Vec<T>>` 多级方法、`Box<HashMap>`、std/async/TLS/threads、allocator/Region/PlatformSpec）；GAP-03 余项（FnMut/FnOnce、`*r` 引用 T/更广自别名、自定义迭代器、OQ-U-07/08/09/线程锁 SMP）；GAP-28 余项（位域、const 泛型、`const fn` 长度位置、非零指针静态初值）；GAP-07 `validate`/EFAULT/页表/CR3/32 位 hosted-内核堆/`cap_revoke_all(domain)`/TOCTOU/DMA；GAP-25 余项（夜间 `-Hours 8` 实跑、Linux 宿主全量、多机/RSS、parser 形式等价、liveness worklist/readall 40k 14.9s、`entry_alloca`）；GAP-19/GL-04f 余项（`if let`/`while let`/`let ... else`/元组·结构体模式 match/模式糖/`fmt` 折行）；GL-11a 余项；GL-08/09/10；手册/dogfood/契约；COMMON-01。
- **GAP-03/GL-11c 仍 🟡（本轮补 Box 链 for-each 自动解引用；HashMap 其他键值/Entry/std/async/TLS/threads 等仍在）；GAP-28、GAP-07/25/30、GAP-19/GL-04f 仍 🟡；Gate-L 未过、无发布**；诊断码 **102**；测试 **1694**；文法 69/95/17；bins 128。
