# GAP-28/GL-11a `const` 指针常量——`const P: *const T = N`（整取 static 地址）/ `= &(*B)[i]` / `= &(*X).a` / `= &(*M)[1][0]` / `= &(*N)`（静态内常量偏移，const 初值放行 `&T → *const T`）；读取作运行期指针（`ptr @N` / `getelementptr inbounds i8, ptr @N, i64 off`，`Rvalue::GlobalAddr { name, offset }`）；`const` 指针可作 static 初值与指针数组元素/别名；`const_strings.rs` 7→10；测试 1699→1702；H3 仍过

> 台账：**B2** `docs/l9.5/mainline-40-rounds-2026-12-20-b2.md` R27；起点 HEAD `e1e30bf`（B2-R26 收口）。
> 性质：**GL-11a/GAP-28（编译期/静态）**——续 R25/R26 指针静态初值：**`const` 指针值**仍缺：`const P: *const i64 = N` 报 `E-UNSUPPORTED`「不能引用其它 static」；`const P: *const u8 = &(*B)[1]` 被 checker 拒（`&u8` vs `*const u8`；R25/R26 的 `&T → *const T` 只在 static 初值）；`const` 初值里也不认 `&(*B)[i]`。本轮补：`const` 指针常量（初值 = 不可变 static 地址/静态内常量偏移）+ 读取作运行期指针（`Rvalue::GlobalAddr { name, offset }`，偏移 >0 发 GEP 指令）+ `const` 指针作 static 初值/指针数组元素/别名。**codegen（新 Rvalue 形状 + GEP）轮 → D91 全量门 + 完整 conformance**。
> 诊断码仍 **102**（零新码）；内建名仍 **32 行**；**测试 1699 → 1702（+3：`const_strings.rs` 7→10）**；bins 仍 128；文法仍 69/95/17。

## 1. 背景（GAP-28 余项「const 内 static 地址」/「const 指针」）

- 现状实测（R26 收口后）：
  - `static N: i64 = 7; const P: *const i64 = N` → `E-UNSUPPORTED`「`const P` 的初值必须是常量（不能引用其它 static）」（`eval_const_expr` 的 `GlobalAddr` 分支）；`const P: *const u8 = &(*B)[1]` → checker `E-TYPE-MISMATCH`（`&u8` vs `*const u8`；`&T → *const T` 只在 static 初值）。
  - 运行期 `let p: *const i64 = N`（static 名 = 地址）可用；`Rvalue::GlobalAddr { name }` 已有（`@N`、ptr 类型），但无偏移、无 const 读路径。
  - `const K: i64 = 5`/`const S: &str = "hi"` 正常；const 间前向引用（`const A = B; const B = 7`）正常；`const` 读进 `const` 初值（`const A = K`）正常。
  - 函数：`fn read(p: *const i64) i64` 间接读正常。
- 本轮：`const P: *const T = <static 地址/静态内常量偏移>`；读 `P` 得运行期指针（`ptr @N` 或 GEP 指令）；`const` 指针可作 `static mut` 初值、指针数组元素；别名 `const Q: *const T = P`。

## 2. 设计（B2-R27）

- **Checker**（`crates/l-hir/src/check.rs`）：`static_ptr_coercion` 标志在 **const 初值** `infer` 期间也置 `true`（`&T → *const T` 仅初值；普通 `let`/参数/返回值不自动强转；`&mut → *mut` 非零仍不支持）；`const` 的 `Sync` 不适用（const 无地址）；`*mut` const 初值仍 `E-TYPE-MISMATCH`。
- **MIR**（`crates/l-mir/src/mir.rs`）：`Rvalue::GlobalAddr { name, offset }`（加 `offset: u64`；运行期 static 名取址 = 0；const 指针偏移读 >0）。
  - 同步站点：`emit.rs`（`emit_rvalue`：offset 0 → `@name`；>0 → 新发 `getelementptr inbounds i8, ptr @name, i64 off` 指令，返回临时寄存器；**指令语法不带括号**，与常量表达式区分）、`print.rs`（`&name` / `&name+off`）、`verify.rs`（`{ name, .. }`）、`lower.rs`（运行期 `GlobalAddr` 构造 offset 0）；`dce.rs`/`move_check.rs`/`check.rs` 的 `{ .. }` 模式不变。
- **Lowering**（`crates/l-mir/src/lower.rs`）：
  - `const` 声明校验循环：期望 `*const T` 时走 `eval_static_init`（与 static 同源；`= N`/`= &(*B)[i]`/`= &(*X).a` → `PtrToGlobal`；`0i64 as *const T` → `Zero` 仍可通过校验）；其余 const 走 `eval_const_expr`。
  - `lower_const`：`*const T` → `eval_static_init`；`const_value_rvalue` 新增 `TyData::Ptr { mutable: false, .. }` 分支：`GlobalInit::PtrToGlobal { name, offset }` → `Rvalue::GlobalAddr { name, offset }`（零指针常量 → `None` → 既有「类型目前不能在函数体里读取」诊断，边界）。
  - `eval_static_init`（`*const T` 分支）新增：改 `HirExprKind::Const(id)` → 取该 const 的初值表达式再走 `eval_static_ptr_init`（支持 `static ... = P` 与 `[P, Q]` 指针数组；**常量链不展开**，`const Q = P` 的读取靠 `eval_static_init` 在 Const 分支递归求值——别名在静态初值/运行时读均可用）。
  - `FnBuilder` 增 `statics: &'a [l_hir::hir::HirStatic]`（`lower_const` 里求 const 指针重定位需要目标 static 名字/类型/不可变性）；`FnBuilder::new` 默认 `&[]`，函数构建处设 `b.statics = &hir.statics`。
- **Emit**：见上（`Rvalue::GlobalAddr` offset 发 GEP 指令）；`GlobalInit::PtrToGlobal` 的 GEP 常量（R25/R26）不变（括号常量表达式）。
- **未改**：`eval_const_expr` 的 `GlobalAddr`/`FnRef`（const 读进 const 表达式、枚举载荷里的指针仍拒）；static 初值聚合递归（R26）；借用/能力/域、诊断码/内建名。

## 3. 行为（探针 + 测试；两路 `--run` exit 0）
| 形态 | 说明 |
|---|---|
| `const P_N: *const i64 = N`；`unsafe { x = *P_N }` | 7；IR `ptr @N` |
| `const P_ELEM: *const u8 = &(*B)[1]`；`*P_ELEM` | 105；IR `getelementptr inbounds i8, ptr @B, i64 1`（指令） |
| `const P_FIELD: *const i64 = &(*X).b`；`*P_FIELD` | 4；IR `getelementptr inbounds i8, ptr @X, i64 8` |
| `const P_NEST: *const u8 = &(*M)[1][0]`；`*P_NEST` | 3；IR `getelementptr inbounds i8, ptr @M, i64 2` |
| `const P_REF: *const i64 = &(*N)`；`*P_REF` | 7（显式解引用取址） |
| `const P_ALIAS: *const i64 = P_N`；`*P_ALIAS` | 7（别名）；`read(P_N)`/`read(P_FIELD)` 传参 7/4 |
| `const P_ZERO: *const i64 = 0i64 as *const i64`（仅声明） | 声明/校验通过；读取 → `E-UNSUPPORTED`「类型目前不能在函数体里读取」（边界） |
| `static mut SP: *const i64 = P_N`；`**SP` | 7；IR `@SP = internal global ptr @N` |
| `static mut SPA: [*const i64; 2] = [P_N, P_FIELD]`；`*((*SPA)[1])` | 4；IR `[2 x ptr] [ptr @N, ptr getelementptr inbounds (i8, ptr @X, i64 8)]` |
| `static mut SPE: *const u8 = P_ELEM`；`**SPE` | 105；IR `ptr getelementptr inbounds (i8, ptr @B, i64 1)`（GEP 常量） |
| `const K: i64 = 5`；`const S: &str = "hi"`；`const A: i64 = K` | 不变（5 / str_eq / 7） |
| 负例：`const P: *mut i64 = N`；`&(*B)[0]` 给 `*const i64`；`&N`（`&*const T`）；`= B`；`&(*X)`；`= 5i64` | `E-TYPE-MISMATCH` |
| 负例：`const P: *const u8 = &(*B)[5]` | `E-INDEX-OOB` |
| 负例：`const PS: [*const i64; 2] = [N, N]`（const 聚合内指针） | `E-UNSUPPORTED`（通用求值拒；边界） |

## 4. 测试（`const_strings.rs` 7→10；测试 1699→1702；bins 128）
- **`const_pointer_constants`**：`N`/`B`/`M`/`X`；`P_N`/`P_ELEM`/`P_FIELD`/`P_NEST`/`P_REF`/`P_ALIAS`/`P_ZERO`/`K`；`read(p: *const i64)`；`main` 10 路断言（`*P_N`、`*P_ELEM`、`*P_FIELD`、`*P_NEST`、`*P_REF`、`*P_ALIAS`、`read(P_N)`/`read(P_FIELD)`、`*q + *P_N`、`K`）；两路 `--run` exit 0；`--emit-ir` 断言 `ptr @N`、`getelementptr inbounds i8, ptr @B, i64 1`、`getelementptr inbounds i8, ptr @X, i64 8`、`getelementptr inbounds i8, ptr @M, i64 2`。
- **`const_pointer_in_static_initializers`**：`P_N`/`P_FIELD`/`P_ELEM` + `SP`/`SPA`/`SPE`；`main` 4 路断言（`**SP`、`*((*SPA)[0/1])`、`**SPE`）；`--emit-ir` 断言 `@SP = internal global ptr @N`、`@SPA = internal global [2 x ptr] [ptr @N, ptr getelementptr inbounds (i8, ptr @X, i64 8)]`、`@SPE = internal global ptr getelementptr inbounds (i8, ptr @B, i64 1)`。
- **`const_pointer_boundaries`**：9 负例（`*mut` const、元素类型不符、`&N`、数组当元素指针、结构体当 `*const i64`、越界 `E-INDEX-OOB`、零指针常量读取 `E-UNSUPPORTED`、const 指针数组 `E-UNSUPPORTED`、`= 5i64` 非指针 `E-TYPE-MISMATCH`）；R25 `static_pointer_boundaries` 的 `n3` 改为 `const PC: *mut i64 = N`（const 指针常量已由 R27 支持）。
- 头注释更新（R27 交付/IR/边界）；回归见台账。

## 5. 性能/H3（B2-R27 后）
`scripts\stress-h3.ps1 -Scale 1.0`（2026-12-21 18:49）：10k-fn 2.56s/181.7MB；10k-fields 0.28s/4.7MB；**100k-lines 3.11s/262.1MB**（预算 10s/2048MB；本轮机器负载偏高）；200-deep 0.28s exit1；many-blocks-4k 0.83s/66.5MB；test 7.13s；**H3 STRESS PASSED**（硬预算下）；H3 用例无 const 指针常量（只新增 const 初值求值分支与 `Rvalue::GlobalAddr` 偏移发射，不影响热路径/普通代码生成）；100k 行 R26 2.22→3.11s（负载噪声，仍远低于 10s 预算）；readall 40k 不受影响（R7 边界 ~14.9s）。

## 6. precheck、门、提交（回填）
- 测试数：1699 → **1702**；诊断码 **102**；内建名 **32 行**；文法 69/95/17。
- precheck 尝试 1 通过（2026-12-21 18:51:48–18:58:48，≈420.5s；开跑 HEAD `4e49f4b`（B2-R26 收口 `e1e30bf` + 修复 AI 并行 `4e49f4b`（18:39:46，仅 `待修清单` 检查/维护；早于 precheck 开始，门窗口 `4e49f4b..HEAD` 空，无需 P-51）；修复 AI 窗口 423–462 已收尾、待命；D91 门中只读/待命）+R27；`CARGO_INCREMENTAL=0`）：musl 0、crates 0、lanc 定向 0（68 行/**1017** passed/0 failed/1 ignored：const_strings **10**、for_borrow 4、array_elem_flags 14、checks 382+1 ignored、box_field_move 6、init_flow 10、tuple_syntax 6、dap 107 等；未含 conformance 15）、clippy 0、fmt 0、evidence-counts 0。
- **官方门尝试 2 通过（稳定树；2026-12-21 19:07:48–19:23:57，≈969.2s；开跑 HEAD `4e49f4b`（B2-R26 收口 + 修复 AI 待修清单维护；树含 R27 未提交改动；D91 门中 → 窗内无提交 `4e49f4b..HEAD` 空）**：**exit 0 / 1702 passed / 0 failed / 6 ignored / 145 行 / 969.2s / `QUALITY GATE PASSED` / 门后孤儿 0**；fmt 0、clippy 0、Linux musl 过；QEMU boot smoke + H1 fuzz；`const_strings` 10、`for_borrow` 4、`array_elem_flags` 14、`array_init` 2、`checks` 382+1 ignored、`box_field_move` 6、`box_heap` 5、`init_flow` 10、`tuple_syntax` 6、`tuple_struct` 2、`real_bench` 5、`conformance` 15（完整）、`grammar_contract` 5、`nll` 2、`cli` 64、`dap` 107 等；`evidence counts` 门内 `EVIDENCE COUNTS OK`。**门尝试 1 失败（18:58:48–19:07:43，≈534.5s；1117 passed/1 failed/1 ignored，止于 `dap`）**：`dap_exception_step_in_then_continue_ends_process` 等 DAP 消息超时（`dap.rs:175` recv 20s；`dap` 106/107；机器负载偏高；本轮未改 DAP、precheck 同测试通过）→ 判定为**测试稳健性 flake**（已登记 `待修清单` §3.2，修复 AI DAP 范围）；重跑尝试 2 通过，作为本轮官方门。**P-51**：窗内无提交（`4e49f4b..HEAD` 空）→ 无需 P-51 重跑；**最终 1702 = 门 1702 + 0**（R26 1699 + `const_strings` +3）。**D91 实测**：precheck 1 次 + 门 2 次（尝试 1 DAP flake、尝试 2 通过）；无代码测试失败；门 969.2s（~16.2min，负载偏高）。
- **P-51**：窗内无提交（`4e49f4b..HEAD` 空）→ 无需 P-51 重跑（门即稳定树）；见上。修复 AI `4e49f4b`（18:39:46，仅待修清单维护）早于 precheck 开始，已计入基线 HEAD。
- 最终：**1702 = 门 1702 + 0**；**提交**：**`2d45c32`**（`check.rs` + `mir.rs` + `lower.rs` + `print.rs` + `verify.rs` + `emit.rs` const 指针常量 + `const_strings.rs` 7→10 + `evidence-counts.json`、R27 证据、P-106、21 §339、22 GAP-28、17 GL-11a、三环 GL-11a + 状态提交）；**门后孤儿 0**；**下一轮 B2-R28 自动开始**。

## 7. 边界（如实）与后续
- **边界**：零指针常量（`const Z: *const T = 0i64 as *const T`）可声明/校验但读取仍 `E-UNSUPPORTED`（「类型目前不能在函数体里读取」）；`*mut` const 初值不支持（`&T → *const T` 仅共享引用）；`const` 聚合里的指针（`const PS: [*const T; 2] = [N, N]`、`const S { p: *const T }`）不支持（`E-UNSUPPORTED`）；枚举载荷里的指针/函数指针不支持（R26 边界）；读 `const` 指针进 `const` 初值表达式（如 `const K: i64 = *P` 或指针 const 与算术/转换组合）不支持；`const` 指针在 `const fn` 内使用不支持（`const fn` 常量求值器无 static 上下文）；`&(*B)[i]` 常量下标常量越界由 checker 报 `E-INDEX-OOB`；static 前向引用不支持（目标 static 须先声明）；`fn` 指针常量（`const F: fn(..) = inc`）不支持（`const` 期望 `Fn` 类型未走 `eval_static_init` 的函数指针分支；边界）；跨目标/动态链接重定位、`ptr→usize` 常量转换、packed 字段未测；H3 无覆盖；未做形式化常量求值等价。
- 仍缺（D90 全部 1.0 必做）：**GAP-28 余项**（位域/寄存器布局、const 泛型、`const fn` 长度位置、`*mut` 非零、`static` 前向引用、枚举内指针、闭包/条件函数指针初值、const 指针聚合/零指针读取/const fn 内 const 指针、fn 指针常量）；GAP-03 余项（FnMut/FnOnce、`*r` 引用 T、自定义迭代器、OQ-U-07/08/09/线程锁 SMP）；GL-11c 余项（HashMap 其他键值/`Entry`/`for`/`try_with_capacity`、`Box<Vec<T>>` 多级方法、`Box<HashMap>`、std/async/TLS/threads、allocator/Region/PlatformSpec）；GAP-07 `validate`/EFAULT/页表/CR3/32 位 hosted-内核堆/`cap_revoke_all(domain)`/TOCTOU/DMA；GAP-25 余项（夜间 `-Hours 8`、Linux 宿主全量、多机/RSS、parser 形式等价、liveness worklist）；GAP-19/GL-04f 余项（`if let`/`while let`/`let ... else`/块表达式/元组·结构体模式 match）；GL-08/09/10、手册/dogfood/契约、COMMON-01。
- **GAP-28/GL-11a 仍 🟡（本轮补 const 指针常量与运行期 GEP 读取；位域、const 泛型、`const fn` 长度位置、`*mut` 非零、static 前向引用、枚举内指针等仍在）；GAP-03、GL-11c/GAP-30、GAP-07/25、GAP-19/GL-04f 仍 🟡；Gate-L 未过、无发布**；诊断码 **102**；测试 **1702**；文法 69/95/17；bins 128。
