# GAP-28/GL-11a `*mut` 非零静态初值——`static mut P: *mut T = X`（X 为 `static mut`）/ `= &mut (*X)` / `= &mut (*B)[i]` / `= &mut (*SX).b` / `= &mut (*M)[1][0]` / `[*mut T; N] = [X, Y]` / `[&mut (*B)[i], …]` / `= B`；`&(*X)` → `*const T`；并拒绝不可变 `static` 取 `&mut`（`E-ASSIGN-IMMUTABLE`，修只读全局静默丢写）；`const_strings.rs` 13→15；测试 1705→1707；H3 仍过

> 台账：**B2** `docs/l9.5/mainline-40-rounds-2026-12-20-b2.md` R29；起点 HEAD `8db31797`（B2-R28 收口）。
> 性质：**GL-11a/GAP-28（编译期/静态）+ GAP-03 只读全局写安全**——续 R25–R28 指针/函数指针静态初值：**`*mut` 非零静态初值**此前缺：`static mut P: *mut i64 = X` / `= &mut (*X)`（X 为 `static mut`）→ resolve `E-UNSAFE-REQUIRED`（static 初值里无法写 unsafe）；`&mut T → *mut T` 在 static 初值无强转；`*const T = &(*X)`（X 为 `static mut`）也因 resolve 同一规则被拒。同时发现 **`&mut (*X)`（X 为不可变 `static`）此前被放行**：写只读全局静默丢值/UB（实测 `let p: &mut i64 = &mut (*X); *p = 9; *X` 仍 5）；本轮在 checker 一并拦（`E-ASSIGN-IMMUTABLE`）。**含 resolve/checker/lower 改动 → codegen 轮 → D91 全量门 + 完整 conformance**。
> 诊断码仍 **102**（零新码）；内建名仍 **32 行**；**测试 1705 → 1707（+2：`const_strings.rs` 13→15）**；bins 仍 128；文法仍 69/95/17。

## 1. 背景（GAP-28 余项「`*mut` 非零静态初值」/ GAP-03 只读全局写）

- 现状实测（R28 收口后）：
  - `static mut X: i64 = 5; static mut P: *mut i64 = X` → `E-UNSAFE-REQUIRED`（resolve：static mut 名字必须在 `unsafe` 里；static 初值无法包 unsafe）。
  - `= &mut (*X)` → 同上；`= &(*X)`（→ `*const`）同样 `E-UNSAFE-REQUIRED`；`static mut P: *mut i64 = &mut (*X)` 即使 X 不可变也被放行到 eval → `E-UNSUPPORTED`。
  - `static X: i64 = 5; static mut P: *mut i64 = &mut (*X)`：checker 放行（且**运行期** `let p: &mut i64 = &mut (*X); *p = 9; *X` 仍 5——写只读全局**静默丢值**）；`*mut` 非零静态初值缺失。
  - R25–R28 已支持：static 指针/函数指针/指针聚合/const 指针/const 函数指针/零指针常量读取；不可变 static raw-ptr 仍 `E-STATIC-NOT-SYNC`。
- 本轮：`*mut` 非零静态初值（目标必须是 `static mut`；`= X` / `&mut (*X)` / `&mut (*X).f` / `&mut (*B)[i]` / `= B` 整数组 / 指针数组 / `&mut` 元素数组）；`&(*X)`（X 为 `static mut`）→ `*const T`（只读指针）；**不可变 `static` 的 `&mut` 一律拒绝**（初值与函数内、整体/字段/下标根）。

## 2. 设计（B2-R29）

- **Resolve**（`crates/l-hir/src/resolve.rs`）：`Resolver` 新增 `in_static_init: bool`（默认 false）；static 初值解析前后置 true/false；`static mut` 名字的 `E-UNSAFE-REQUIRED` 检查加 `&& !self.in_static_init`（static 初值里取 `static mut` 的**地址**是编译期重定位；读取其值仍由 lower 的常量求值拒绝：`static mut Q: i64 = *X` → `E-UNSUPPORTED`）。
- **Checker**（`crates/l-hir/src/check.rs`）：
  - `static_ptr_coercion` 在 static 初值（聚合内）期间放行 `&mut T → *mut T`（期望 `*mut T` 且 `T` 匹配；普通 `let`/参数不自动强转）；
  - 新增 `static_muts: Vec<bool>`（各 static 是否 mut）与 `place_root_static_mut(expr)`：沿 `Deref`/`Field`/`Index` 找地点根 `GlobalAddr`；Unary `&mut` 分支若根为**不可变 static** → `E-ASSIGN-IMMUTABLE`「不可变 `static` 不能取 `&mut`（只读全局，写入会丢失/UB）」（static 初值与函数内均生效；`&mut (*X)`/`&mut (*X).b`/`&mut (*B)[i]`；`static mut` 目标仍经 resolve 的 unsafe 规则）。
- **Lowering**（`crates/l-mir/src/lower.rs`）：
  - `eval_static_init` 的指针分支：`*const T` **或** `*mut T` 都先试 `eval_static_ptr_init`；
  - `eval_static_ptr_init`：期望 `Ptr { mutable: want_mut, inner }`——`= X`（`GlobalAddr`）要求 `st.mutable == want_mut`（`*mut` 只能指向 `static mut`；`*const` 只能整取不可变 static——`= X` 对 mutable 目标类型是 `*mut T` 本就不匹配）；`= &PLACE`（`UnOp::Ref | UnOp::RefMut`）→ `static_place_offset`：`want_mut` 时要求目标 `static mut`；`*const` 允许目标为不可变或 `static mut`（`&(*X)` 只读指针指向可变全局）；`want_mut` 且目标不可变 → 不可达（checker 已 `E-ASSIGN-IMMUTABLE`）。
  - `const` 路径不变（`*mut` const 仍不支持；`const P: *mut i64 = X` → `E-UNSAFE-REQUIRED`——const 初值无 `in_static_init`）。
- **未改**：MIR 结构/Rvalue/emit（复用 R25 的 `GlobalInit::PtrToGlobal` 重定位与 GEP 常量）；`const` 求值；R26–R28 的聚合/函数指针/零指针；诊断码/内建名。

## 3. 行为（探针 + 测试；两路 `--run` exit 0）
| 形态 | IR / 运行期 |
|---|---|
| `static mut X: i64 = 5; static mut P_X: *mut i64 = X` | `@P_X = internal global ptr @X`；`**P_X`=5；`**P_X = 9` 后 `*X`=9 |
| `static mut P_R: *mut i64 = &mut (*X)` | `ptr @X`；写回 `**P_R = 13` → `*X`=13 |
| `static mut PC: *const i64 = &(*X)` | `ptr @X`；`**PC`=13（只读指针指向可变全局） |
| `static mut P_B: *mut [u8;3] = B`；`(**P_B)[2]` | `ptr @B`；33 |
| `static mut P_E: *mut u8 = &mut (*B)[1]`；写回 | `ptr getelementptr inbounds (i8, ptr @B, i64 1)`；105→77 |
| `static mut P_F: *mut i64 = &mut (*SX).b`；写回 | GEP 偏移 8；4→44（`(*SX).b`=44） |
| `static mut P_M: *mut u8 = &mut (*M)[1][0]` | GEP 偏移 2；3 |
| `static mut PA: [*mut i64; 2] = [X, Y]` | `[2 x ptr] [ptr @X, ptr @Y]`；`*((*PA)[1])`=11 |
| `static mut PE: [*mut u8; 2] = [&mut (*B)[0], &mut (*B)[2]]` | `[2 x ptr] [ptr @B, GEP +2]`；33 |
| 负例：`static P: *mut i64 = &mut (*X)`（不可变 static） | `E-STATIC-NOT-SYNC` |
| 负例：`static X: i64; static mut P: *mut i64 = &mut (*X)`；函数内 `let p: &mut i64 = &mut (*X)`；`&mut (*X).b` | `E-ASSIGN-IMMUTABLE`（只读全局不可 `&mut`） |
| 负例：`= &(*X)` 给 `*mut i64`；`= X`（不可变）给 `*mut i64`；`= 5i64` | `E-TYPE-MISMATCH` |
| 负例：`static mut Q: i64 = *X`（读 static mut 值） | `E-UNSUPPORTED` |
| 负例：`const P: *mut i64 = X` | `E-UNSAFE-REQUIRED` |

## 4. 测试（`const_strings.rs` 13→15；测试 1705→1707；bins 128）
- **`static_mut_pointer_initializers`**：`X`/`Y`/`B`/`M`/`SX`；`P_X`/`P_R`/`P_B`/`P_E`/`P_F`/`P_M`/`PA`/`PE`/`PC`；`main` 12 路断言（`**P_X`=5、写 `**P_X=9`→`*X`=9、`**P_R=13`→`*X`=13、`**PC`=13、`**P_E`=105→写 77 后 `(*B)[1]`=77、`**P_F`=4→写 44 后 `(*SX).b`=44、`**P_M`=3、`*((*PA)[1])`=11、`*((*PE)[1])`=33、`(**P_B)[2]`=33）；两路 `--run` exit 0；`--emit-ir` 9 条断言（`@P_X`/`@P_R`/`@P_B`/`@P_E` GEP+1/`@P_F` GEP+8/`@P_M` GEP+2/`@PA [2 x ptr]`/`@PE [ptr @B, GEP+2]`/`@PC`）。
- **`static_mut_pointer_and_immut_boundaries`**：9 负例——不可变 raw-ptr static `E-STATIC-NOT-SYNC`；初值内/函数内/字段的不可变 static `&mut` → `E-ASSIGN-IMMUTABLE`；`&(*X)` 给 `*mut`、不可变 `= X` 给 `*mut`、`= 5i64` → `E-TYPE-MISMATCH`；`static mut Q = *X` → `E-UNSUPPORTED`；`const P: *mut i64 = X` → `E-UNSAFE-REQUIRED`。
- R25 `static_pointer_boundaries` 的 `n4` 改为 `static mut P: *const u8 = &mut (*B)[1]`（`E-TYPE-MISMATCH`；`&(*B)[1]` 只读指针指向可变全局已由 R29 支持）。
- 头注释更新（R29 交付/IR/边界）；回归见台账。

## 5. 性能/H3（B2-R29 后）
`scripts\stress-h3.ps1 -Scale 1.0`（2026-12-21 20:12）：10k-fn 2.90s/177.0MB；10k-fields 0.28s/4.7MB；**100k-lines 3.13s/251.7MB**（预算 10s/2048MB；负载偏高）；200-deep 0.29s exit1；many-blocks-4k 1.14s/66.1MB；test 7.81s；**H3 STRESS PASSED**（硬预算下）；H3 用例无 `*mut` 静态初值（只新增 resolve 初值标志、checker 根检查、lower 的 `*mut` 重定位分支，不影响热路径/生成代码）；100k 行 R28 3.18→3.13s（负载噪声，仍远低于 10s 预算）；readall 40k 不受影响（R7 边界 ~14.9s）。

## 6. precheck、门、提交（回填）
- 测试数：1705 → **1707**；诊断码 **102**；内建名 **32 行**；文法 69/95/17。
- precheck 尝试 2 通过（2026-12-21 20:22:47–20:28:32，≈344.5s；开跑 HEAD `8db31797`（B2-R28 收口；修复 AI 窗口 423–462 已收尾、待命；D91 门中只读/待命）+R29；`CARGO_INCREMENTAL=0`）：musl 0、crates 0、lanc 定向 0（68 行/**1022** passed/0 failed/1 ignored：const_strings **15**、for_borrow 4、array_elem_flags 14、checks 382+1 ignored、box_field_move 6、init_flow 10、tuple_syntax 6、dap 107 等；未含 conformance 15）、clippy 0、fmt 0、evidence-counts 0。历史：尝试 1（20:15:06–20:22:16，≈429.7s）clippy 101「calls to `push` immediately after creation」×1（`const_strings.rs` 新测试 `static_mut_pointer_and_immut_boundaries` 的 `Vec::new()`+push → 加 `#[allow(clippy::vec_init_then_push)]`；测试 1022/0/1 全过）→ 修后 clippy 0/fmt 0，重跑尝试 2 通过。
- **官方门尝试 2 通过（稳定树；2026-12-21 20:39:50–20:55:13，≈923.1s；开跑 HEAD `8db31797`（B2-R28 收口；树含 R29 未提交改动；D91 门中修复 AI 只读/待命 → 窗内无提交 `8db31797..HEAD` 空）**：**exit 0 / 1707 passed / 0 failed / 6 ignored / 145 行 / 923.1s / `QUALITY GATE PASSED` / 门后孤儿 0**；fmt 0、clippy 0、Linux musl 过；QEMU boot smoke + H1 fuzz；`const_strings` 15、`for_borrow` 4、`array_elem_flags` 14、`array_init` 2、`checks` 382+1 ignored、`box_field_move` 6、`box_heap` 5、`init_flow` 10、`tuple_syntax` 6、`tuple_struct` 2、`real_bench` 5、`conformance` 15（完整）、`grammar_contract` 5、`nll` 2、`cli` 64、`dap` 107 等；`evidence counts` 门内 `EVIDENCE COUNTS OK`。**门尝试 1 失败（20:28:32–20:39:44，≈672.3s；1122 passed/1 failed/1 ignored，止于 `dap`）**：`dap_pause_during_step_in_into_long_call_then_continue` 超时（`dap.rs:15980`；`dap` 106/107；机器负载偏高；本轮未改 DAP、precheck 同测试通过）→ 测试稳健性 flake（已登记 `待修清单` §3.2，修复 AI DAP 范围；R26/R27 亦各 1 次）；重跑尝试 2 通过作为本轮官方门。**P-51**：窗内无提交（`8db31797..HEAD` 空）→ 无需 P-51 重跑（门即稳定树）；**最终 1707 = 门 1707 + 0**（R28 1705 + `const_strings` +2）。**D91 实测**：precheck 2 次（1 次 clippy 修 + 通过）+ 门 2 次（尝试 1 DAP flake、尝试 2 通过）；无代码测试失败；门 923.1s（~15.4min，负载偏高）。
- **P-51**：窗内无提交（`8db31797..HEAD` 空）→ 无需 P-51 重跑（门即稳定树）；见上。
- 最终：**1707 = 门 1707 + 0**；**提交**：**`c1436cc2`**（`resolve.rs` + `check.rs` + `lower.rs` `*mut` 静态初值 + checker 不可变 static `&mut` 拒绝 + `const_strings.rs` 13→15 + `evidence-counts.json`、R29 证据、P-108、21 §341、22 GAP-28、17 GL-11a、三环 GL-11a + 状态提交）；**门后孤儿 0**；**下一轮 B2-R30 自动开始**。

## 7. 边界（如实）与后续
- **边界**：**`&mut` 借用的基仍未做完整可变性检查**——`let x: i64 = 5; let p: &mut i64 = &mut x; *p = 9` 仍被放行（局部/局部字段的 `&mut` 不可变基；R29 只堵了不可变 `static` 根，已登记 `待修清单` §3.2 / GAP-03 余项）；`*mut` 指针指向 `static mut` 的写回只能经 `**P`（`(*P).field` 直接经裸指针访问字段仍拒——「不能直接透过裸指针访问字段」既有规则）；`*mut` const 初值不支持（`const P: *mut i64 = X` → `E-UNSAFE-REQUIRED`；const 无 static-init 语境）；`*mut` 目标为不可变 static 不支持（`= &mut (*X)` 被拦）；`static mut` 值读取写进初值（`*X`）不支持；`static` 前向引用不支持；`*mut` 静态初值与函数指针/const 指针聚合混合（`struct { p: *mut T, f: fn(..) }`）未单测（应可，聚合递归 + `*mut` 分支）；动态下标 `&mut (*B)[i]`（i 非常量）不支持（同 R25）；跨目标/动态链接重定位、`ptr→usize` 常量转换、packed 字段未测；H3 无覆盖；未做形式化常量求值等价。
- 待修登记（§3.2）：`&mut` 基可变性检查（局部/字段）——建议 checker Unary `&mut` 对地点基做 `place_mutability`（`let x` 不可变 → `E-ASSIGN-IMMUTABLE`）；R29 已先堵 `static` 根。
- 仍缺（D90 全部 1.0 必做）：**GAP-28 余项**（位域/寄存器布局、const 泛型、`const fn` 长度位置、`static` 前向引用、枚举内指针、闭包/条件函数指针初值、const 指针/函数指针聚合、`const fn` 内 const 指针、两层以上别名）；GAP-03 余项（FnMut/FnOnce、`&mut` 基可变性检查、`*r` 引用 T、自定义迭代器、OQ-U-07/08/09/线程锁 SMP）；GL-11c 余项（HashMap 其他键值/`Entry`/`for`/`try_with_capacity`、`Box<Vec<T>>` 多级方法、`Box<HashMap>`、std/async/TLS/threads、allocator/Region/PlatformSpec）；GAP-07 `validate`/EFAULT/页表/CR3/32 位 hosted-内核堆/`cap_revoke_all(domain)`/TOCTOU/DMA；GAP-25 余项（夜间 `-Hours 8`、Linux 宿主全量、多机/RSS、parser 形式等价、liveness worklist）；GAP-19/GL-04f 余项（`if let`/`while let`/`let ... else`/块表达式/元组·结构体模式 match）；GL-08/09/10、手册/dogfood/契约、COMMON-01。
- **GAP-28/GL-11a 仍 🟡（本轮补 `*mut` 非零静态初值；位域、const 泛型、`const fn` 长度位置、`static` 前向引用、枚举内指针等仍在）；GAP-03（新增「`&mut` 基可变性检查」余项）、GL-11c/GAP-30、GAP-07/25、GAP-19/GL-04f 仍 🟡；Gate-L 未过、无发布**；诊断码 **102**；测试 **1707**；文法 69/95/17；bins 128。
