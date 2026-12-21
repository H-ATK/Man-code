# GAP-28/GL-11a 函数指针静态初值 + 指针/函数指针聚合初值——`static P: fn(..) -> R = f`、`[fn(..) -> R; N] = [f, g]`/`[f; N]`、结构体函数指针字段、`static mut PS: [*const T; N] = [N1, N2]`/`[&(*B)[i], …]`/`[N; N]`、结构体指针字段（含嵌套）与二维表；`GlobalInit::FnPtr` + `eval_static_init` 递归；`const_strings.rs` 4→7；测试 1696→1699；H3 仍过

> 台账：**B2** `docs/l9.5/mainline-40-rounds-2026-12-20-b2.md` R26；起点 HEAD `1c97f02`（B2-R25 收口；R25 收口后曾按用户指示暂停，恢复后从 B2-R26 继续）。
> 性质：**GL-11a/GAP-28（编译期/静态）**——续 R25 非零指针静态初值：R25 只支持**顶层** `= N`/`= &(*B)[i]`/`= &(*X).a`；**函数指针静态初值**（`= f`）与**聚合内指针/函数指针**（指针数组、函数指针表、结构体字段、重复、嵌套）仍缺：`static P: fn(i64) -> i64 = inc` → `E-UNSUPPORTED`「必须是常量」（eval 不认 `FnRef`）；`static T: [fn() -> i64; 2] = [f, g]`、`static mut PS: [*const i64; 2] = [N1, N2]` 同拒。本轮补：**函数指针静态初值**（含表/结构体/嵌套）+ **指针聚合初值**（数组/重复/结构体/嵌套；含聚合内 `&T → *const T`）。**codegen/聚合初值轮 → D91 全量门 + 完整 conformance**。
> 诊断码仍 **102**（零新码）；内建名仍 **32 行**；**测试 1696 → 1699（+3：`const_strings.rs` 4→7）**；bins 仍 128；文法仍 69/95/17。

## 1. 背景（GAP-28 余项「非零指针/函数指针静态初值」「指针数组/聚合内指针初值」）

- 现状实测（R25 收口后）：
  - `fn inc(x: i64) i64 { … }`；`static P: fn(i64) -> i64 = inc` → `E-UNSUPPORTED`「`static P` 的初值必须是常量（必须是常量）」（`eval_const_expr` 的 `FnRef` 落 `_ => 必须是常量`）；`[fn() -> i64; 2] = [f, g]`、`S { f: fn(..), k: i64 }` 同拒（`eval_const_expr` 聚合逐元素走 `eval_const_expr`）。
  - `static mut PS: [*const i64; 2] = [N, N]` → `E-UNSUPPORTED`「不能引用其它 static」（数组元素走 `eval_const_expr` 的 `GlobalAddr`）；`[&(*B)[0], &(*B)[1]]` 更早被 checker 拒（`&u8` vs `*const u8`；R25 的 `&T → *const T` 只在 static 顶层）。
  - 函数指针本地使用正常：`let p: fn(i64) -> i64 = f; p(41)` run 0；`let p: *const i64 = &7i64` 仍 `E-TYPE-MISMATCH`（无隐式 `&T → *const T`）。
  - 不可变 raw-ptr static（`static PS: [*const i64; 2]`）→ 既有 `E-STATIC-NOT-SYNC`（裸指针非 Sync）；**函数指针是 Sync** → 不可变函数指针表合法（常见：中断/向量表）。
  - `static` 名=地址：读 `static P: fn(..) -> R` 用 `let p: fn(..) -> R = init; unsafe { p = *P }`；表用 `unsafe { p = (*T)[i] }`；结构体字段 `unsafe { p = (*OPS).f }`；fn ptr static `*P` 是 fn ptr 值（与 R25 的 `*const T` 静态不同，后者需 `**P` 读指向值）。
- 本轮：顶层 static 初值求值升级为**指针/函数指针感知递归**（`eval_static_init`）；checker 在 static 初值（含聚合元素/字段）期间允许 `&T → *const T`；codegen 函数指针符号与普通调用一致（`fn_symbol`）。

## 2. 设计（B2-R26）

- **Checker**（`crates/l-hir/src/check.rs`）：
  - `Checker` 新增 `static_ptr_coercion: bool`（默认 `false`）；static 初值循环 `infer` 前后置 `true`/`false`；
  - Unary `&` 分支：`!mutable && static_ptr_coercion` 且期望类型是 `*const T`、引用内类型 `== T` → 直接返回期望类型（`&T → *const T` 吸收；仅 static 初值，含数组元素/结构体字段/嵌套；`&mut → *mut` 非零仍不支持；普通 `let`/参数/返回值不自动强转）；
  - 仍保留 R25 顶层 `ptr_from_ref_coercion`（与上述一致，兼容）；`static` 的 `Sync` 规则不变（函数指针表可 immutable；raw-ptr 聚合需 `static mut`）。
- **MIR**（`crates/l-mir/src/mir.rs`）：`GlobalInit::FnPtr { fn_id: u32 }`——索引 `Mir.fns`（函数指针符号由 codegen `fn_symbol` 决定，避免在 lower 复制 mangle/属性规则）。
- **Lowering**（`crates/l-mir/src/lower.rs`）：
  - 新 `eval_static_init(expr, expected, types, consts, fns, statics, ctx) -> Result<GlobalInit, (Span, String)>`：
    1. 期望 `fn(..) -> R` 且 expr 是 `HirExprKind::FnRef(id)` → `GlobalInit::FnPtr { fn_id: id.0 }`；
    2. 期望 `*const T` → 先试 R25 的 `eval_static_ptr_init`（`= N`/`= &(*B)[i]`/`= &(*X).a`），未命中回退通用求值（如 `0i64 as *const T`）；
    3. 期望 `[T; N]` + `ArrayLit`（长度吻合）→ 逐元素递归 → `Aggregate`；`Repeat`（`[v; N]`）→ 逐元素递归 N 次（N=0 → `Zero`）；
    4. 期望结构体 + `Call{callee: Callee::Struct}` → 按声明序逐字段递归 → `Aggregate`；
    5. 其余（标量、`const` 读、字符串、枚举、`const fn`、`match`、字段/下标读等）→ `eval_const_expr`（行为不变）。
  - static 循环改用 `eval_static_init`（错误映射同前：`E-ASSERT-FAILED` / `E-UNSUPPORTED`）；`eval_const_expr` 的 `GlobalAddr`/`FnRef` 分支不变（`const` 读路径、枚举载荷里的指针/函数指针仍拒）。
  - 未改：`const` 求值路径、运行期 `FnAddr`/`GlobalAddr` 降级、借用/能力/域、诊断码/内建名。
- **Codegen**（`crates/l-codegen-llvm/src/emit.rs`）：`global_init_text` 新增 `fns: &[MirFn]` 参数（3 个调用点：全局循环 + 数组/结构体聚合递归）；`GlobalInit::FnPtr { fn_id }` → 值文本 `@{fn_symbol(&fns[fn_id])}`（配合全局/元素类型 `ptr` → `ptr @l.inc`）；`init_const_bytes` 加不可达臂。
  - 指针聚合直接复用 R25 的 `PtrToGlobal`（`@N` / `getelementptr inbounds (i8, ptr @N, i64 off)`）作数组元素/结构体字段。

## 3. 行为（探针 + 测试；两路 `--run` exit 0）
| 形态 | IR | 运行期 |
|---|---|---|
| `static P: fn(i64) -> i64 = inc`（immutable；fn ptr Sync） | `@P = internal constant ptr @l.inc` | `let mut p: fn(i64)->i64 = inc; unsafe { p = *P }; p(41)` → 42 |
| `static mut PM: fn(i64) -> i64 = dec` | `@PM = internal global ptr @l.dec` | `p = *PM; p(43)` → 42 |
| `static T: [fn(i64) -> i64; 2] = [inc, dec]` | `@T = internal constant [2 x ptr] [ptr @l.inc, ptr @l.dec]` | `p = (*T)[1]; p(43)` → 42；`p = (*T)[0]; p(41)` → 42 |
| `static R: [fn(i64) -> i64; 3] = [inc; 3]` | `@R = internal constant [3 x ptr] [ptr @l.inc, ptr @l.inc, ptr @l.inc]` | `p = (*R)[2]; p(0)` → 1 |
| `struct Ops { f: fn(i64)->i64, k: i64 }; static OPS: Ops = Ops(inc, 10)` | `@OPS = internal constant %struct.0 { ptr @l.inc, i64 10 }` | `p = (*OPS).f; p(1)` → 2；`(*OPS).k` → 10 |
| `static M: [[fn(i64)->i64; 2]; 2] = [[inc, dec], [dec, inc]]` | `@M = internal constant [2 x [2 x ptr]] [[2 x ptr] [ptr @l.inc, ptr @l.dec], [2 x ptr] [ptr @l.dec, ptr @l.inc]]` | `(*M)[1][0]` → dec（43→42）；`(*M)[0][1]` → dec |
| `static mut PS: [*const i64; 2] = [N1, N2]` | `@PS = internal global [2 x ptr] [ptr @N1, ptr @N2]` | `*((*PS)[1])` → 22 |
| `static mut PR: [*const i64; 3] = [N1; 3]` | `@PR = internal global [3 x ptr] [ptr @N1, ptr @N1, ptr @N1]` | `*((*PR)[2])` → 11 |
| `static mut PE: [*const u8; 2] = [&(*B)[0], &(*B)[2]]` | `@PE = internal global [2 x ptr] [ptr @B, ptr getelementptr inbounds (i8, ptr @B, i64 2)]` | `*((*PE)[0/1])` → 104/33 |
| `struct Desc { p: *const u8, n: i64 }; static mut D: Desc = Desc(&(*B)[1], 3)` | `@D = internal global %struct.0 { ptr getelementptr inbounds (i8, ptr @B, i64 1), i64 3 }` | `*((*D).p)` → 105；`(*D).n` → 3 |
| `struct Wrap { d: Desc, k: i64 }; static mut W: Wrap = Wrap(Desc(&(*B)[0], 2), 5)` | `@W = internal global %struct.1 { %struct.0 { ptr @B, i64 2 }, i64 5 }` | `*((*W).d.p)` → 104；`(*W).d.n` → 2；`(*W).k` → 5 |
| `static mut M: [[*const i64; 2]; 2] = [[N1, N2], [N2, N1]]` | `@M = internal global [2 x [2 x ptr]] [[2 x ptr] [ptr @N1, ptr @N2], [2 x ptr] [ptr @N2, ptr @N1]]` | `*((*M)[1][0])` → 22 |
| 负例：`static PS: [*const i64; 2] = [N1, N1]`（不可变 raw-ptr 聚合） | — | `E-STATIC-NOT-SYNC` |
| 负例：`static mut PS: [*const i64; 2] = [N1, 3i64]` | — | `E-TYPE-MISMATCH`「数组元素需要 `*const i64`，却得到 `i64`」 |
| 负例：`static P: fn() -> i64 = inc`（inc 是 `fn(i64)->i64`） | — | `E-TYPE-MISMATCH` |
| 负例：`static T: [fn(i64)->i64; 2] = [inc, 3i64]` / `[inc, &inc]` | — | `E-TYPE-MISMATCH` |
| 负例：`enum E { F(fn(i64)->i64) }` / `enum E { P(*const i64) }` 载荷（`static mut`） | — | `E-UNSUPPORTED`（枚举载荷里的函数指针/指针仍拒） |
| 负例：`struct P2 { p: *const i64 }; static mut X: P2 = P2(&(*B)[0])` | — | `E-TYPE-MISMATCH`（字段类型不符） |
| 负例：`let p: *const i64 = &7i64`（非 static 初值） | — | `E-TYPE-MISMATCH`（`&T → *const T` 仅 static 初值放行） |

## 4. 测试（`const_strings.rs` 4→7；测试 1696→1699；bins 128）
- **`static_fn_pointer_tables`**：`inc`/`dec`；`P`/`PM`/`T`/`R`/`OPS`/`M`；`main` 9 路断言（`*P`、`*PM`、`(*T)[0/1]`、`(*R)[2]`、`(*OPS).f`/`k`、`(*M)[1][0]`/`[0][1]`）；两路 `--run` exit 0；`--emit-ir` 5 条断言（`@P = internal constant ptr @l.inc`、`@T = ...[ptr @l.inc, ptr @l.dec]`、`@R = ...[3 x ptr]`、`@OPS = internal constant %struct.0 { ptr @l.inc, i64 10 }`、`@M = [2 x [2 x ptr]] ...`）。
- **`static_pointer_aggregates`**：`N1`/`N2`/`B`；`PS`/`PR`/`PE`/`M`/`D`/`W`；`main` 10 路断言（`*((*PS)[1])`、`*((*PR)[2])`、`*((*PE)[0/1])`、`*((*M)[1][0])`、`*((*D).p)`/`(*D).n`、`*((*W).d.p)`/`(*W).d.n`/`(*W).k`）；两路 `--run` exit 0；`--emit-ir` 6 条断言（`@PS`/`@PR`/`@PE`/`@D`/`@W`/`@M` 全局文本）。
- **`static_pointer_and_fn_aggregate_boundaries`**：9 负例（不可变 raw-ptr 数组、混合指针元素、函数指针签名不符、fn 数组元素不符、枚举载荷 fn/ptr、结构体字段类型不符、非 static 初值 `&T→*const T` 不放行、`[inc, &inc]`）；R25 的 `static_pointer_boundaries` 同步更新：`n7` 改为枚举载荷指针（指针数组已由 R26 支持）。
- 头注释更新（R26 交付/IR/边界）；回归见台账。

## 5. 性能/H3（B2-R26 后）
`scripts\stress-h3.ps1 -Scale 1.0`（2026-12-21 17:57）：10k-fn 2.04s/190.8MB；10k-fields 0.22s/4.7MB；**100k-lines 2.22s/250.6MB**（预算 10s/2048MB）；200-deep 0.22s exit1；many-blocks-4k 0.65s/66.1MB；test 5.40s；**H3 STRESS PASSED**（硬预算下）；H3 用例无函数指针/指针聚合静态初值（只新增 static 初值求值分支与 codegen 全局初值文本/函数符号查找，不影响热路径/普通函数代码生成）；100k 行 R25 2.30→2.22s（噪声内）；readall 40k 不受影响（R7 边界 ~14.9s）。

## 6. precheck、门、提交（回填）
- 测试数：1696 → **1699**；诊断码 **102**；内建名 **32 行**；文法 69/95/17。
- precheck 尝试 3 通过（2026-12-21 18:13:13–18:19:17，≈364.2s；开跑 HEAD `1c97f02`（B2-R25 收口；修复 AI 窗口 423–462 已收尾；D91 门中只读/待命）+R26；`CARGO_INCREMENTAL=0`）：musl 0、crates 0、lanc 定向 0（68 行/**1014** passed/0 failed/1 ignored：const_strings **7**、for_borrow 4、array_elem_flags 14、checks 382+1 ignored、box_field_move 6、init_flow 10、tuple_syntax 6、dap 107 等；未含 conformance 15）、clippy 0、fmt 0、evidence-counts 0。历史：尝试 1（17:59:53–18:07:23，≈450.3s）clippy 101「doc list item without indentation」×1（`lower.rs` `eval_static_init` 文档注释）→ 加空 `///` 分段；测试 1014/0/1 全过；尝试 2（18:07:45–18:12:59，≈314.6s）**DAP 测试 flake**：`dap_exception_step_in_then_continue_ends_process` 等 DAP 消息超时（`dap.rs:175` recv 20s，负载下子进程启动/编译变慢；dap 106/107；本轮未改 DAP）→ 重跑；尝试 3 通过，无代码失败。
- **官方门尝试 1 通过（稳定树；2026-12-21 18:19:17–18:36:59，≈1062.2s；开跑 HEAD `1c97f02`（B2-R25 收口；树含 R26 未提交改动；D91 门中修复 AI 只读/待命 → 窗内无提交 `1c97f02..HEAD` 空）**：**exit 0 / 1699 passed / 0 failed / 6 ignored / 145 行 / 1062.2s / `QUALITY GATE PASSED` / 门后孤儿 0**；fmt 0、clippy 0、Linux musl 过；QEMU boot smoke + H1 fuzz；`const_strings` 7、`for_borrow` 4、`array_elem_flags` 14、`array_init` 2、`checks` 382+1 ignored、`box_field_move` 6、`box_heap` 5、`init_flow` 10、`tuple_syntax` 6、`tuple_struct` 2、`real_bench` 5、`conformance` 15（完整）、`grammar_contract` 5、`nll` 2、`cli` 64、`dap` 107 等；`evidence counts` 门内 `EVIDENCE COUNTS OK`。**P-51**：窗内无提交（`1c97f02..HEAD` 空）→ 无需 P-51 重跑（门即稳定树）；**最终 1699 = 门 1699 + 0**（R25 1696 + `const_strings` +3）。**D91 实测**：precheck 3 次（1 次 clippy 修 + 1 次 DAP 超时 flake 重跑 + 通过）+ 门 1 次；无代码测试失败；门 1062.2s（~17.7min，负载偏高）。
- **P-51**：窗内无提交（`1c97f02..HEAD` 空）→ 无需 P-51 重跑（门即稳定树）；见上。
- 最终：**1699 = 门 1699 + 0**；**提交**：**`3ae43b3`**（`check.rs` + `mir.rs` + `lower.rs` + `emit.rs` 函数指针/指针聚合初值 + `const_strings.rs` 4→7 + `evidence-counts.json`、R26 证据、P-105、21 §338、22 GAP-28、17 GL-11a、三环 GL-11a + 状态提交）；**门后孤儿 0**；**下一轮 B2-R27 自动开始**。

## 7. 边界（如实）与后续
- **边界**：不可变 raw-ptr 聚合仍 `E-STATIC-NOT-SYNC`（需 `static mut`；函数指针表可 immutable）；`const` 初值仍不能引用 static；`&T → *const T` **仅 static 初值**放行（普通 `let`/参数/返回值 `let p: *const i64 = &x` 仍 `E-TYPE-MISMATCH`）；`&mut → *mut` 非零仍不支持；枚举载荷里的指针/函数指针不支持（`E-UNSUPPORTED`）；`*const [T;N]` 指针聚合目标仅静态整体/元素/字段（切片 `*const [T]` 不支持）；函数指针聚合只支持直接函数名（`= f`）；闭包/`dyn Fn`/函数指针常量表达式（如 `if c { f } else { g }`、`&f`、`f as fn(..)`）不支持；`static` 前向引用不支持；偏移仅静态内常量下标/字段链；函数指针表运行时只测到经局部 `p` 调用（`(*T)[i]` 赋值给本地 fn ptr 后调用；`(*T)[i](args)` 直接调用语法不受理——「只能调用函数名」，既有边界）；跨目标/动态链接重定位、`ptr→usize` 常量转换、packed 字段未测；H3 无覆盖；未做形式化常量求值等价。
- 仍缺（D90 全部 1.0 必做）：**GAP-28 余项**（位域/寄存器布局、const 泛型、`const fn` 长度位置、`*mut` 非零、const 内 static 地址、`static` 前向引用、枚举内指针、闭包/条件函数指针初值）；GAP-03 余项（FnMut/FnOnce、`*r` 引用 T、自定义迭代器、OQ-U-07/08/09/线程锁 SMP）；GL-11c 余项（HashMap 其他键值/`Entry`/`for`/`try_with_capacity`、`Box<Vec<T>>` 多级方法、`Box<HashMap>`、std/async/TLS/threads、allocator/Region/PlatformSpec）；GAP-07 `validate`/EFAULT/页表/CR3/32 位 hosted-内核堆/`cap_revoke_all(domain)`/TOCTOU/DMA；GAP-25 余项（夜间 `-Hours 8`、Linux 宿主全量、多机/RSS、parser 形式等价、liveness worklist）；GAP-19/GL-04f 余项（`if let`/`while let`/`let ... else`/块表达式/元组·结构体模式 match）；GL-08/09/10、手册/dogfood/契约、COMMON-01。
- **GAP-28/GL-11a 仍 🟡（本轮补函数指针静态初值 + 指针/函数指针聚合；位域、const 泛型、`const fn` 长度位置、`*mut` 非零、枚举内指针等仍在）；GAP-03、GL-11c/GAP-30、GAP-07/25、GAP-19/GL-04f 仍 🟡；Gate-L 未过、无发布**；诊断码 **102**；测试 **1699**；文法 69/95/17；bins 128。
