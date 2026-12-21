# GAP-28/GL-11a 非零指针静态初值——`static mut P: *const T = N`（整取不可变 static 地址）/ `= &(*B)[i]` / `= &(*X).a` / `= &(*M)[1][0]` / `= &(*W)`（静态内常量字节偏移）；codegen `ptr @N` / `ptr getelementptr inbounds (i8, ptr @N, i64 off)`；`const_strings.rs` 2→4；测试 1694→1696；H3 仍过

> 台账：**B2** `docs/l9.5/mainline-40-rounds-2026-12-20-b2.md` R25；起点 HEAD `dc46234`（B2-R24 收口）。
> 性质：**GL-11a/GAP-28（编译期/静态）**——续 R22 字符串常量/静态初值：`static` 初值已支持标量/数组/结构体/字符串/`const` 引用，但**非零指针静态初值**（表/设备描述符/静态基址指针）缺失：`static mut P: *const i64 = N` 类型可通过但求值报 `E-UNSUPPORTED`「不能引用其它 static」；`= &(*B)[i]` 被 checker 拒（`&u8` vs `*const u8`）。本轮补：顶层 static 指针初值 = **不可变 static 的地址（可带常量字节偏移）**，产出 `GlobalInit::PtrToGlobal` → codegen 指针重定位。**codegen 轮 → D91 全量门 + 完整 conformance**。
> 诊断码仍 **102**（零新码）；内建名仍 **32 行**；**测试 1694 → 1696（+2：`const_strings.rs` 2→4）**；bins 仍 128；文法仍 69/95/17。

## 1. 背景（GAP-28 余项「非零指针静态初值」）

- 现状实测（R24 收口后）：
  - `static N: i64 = 7i64; static mut P: *const i64 = N` → `--check` 过（N 表达式类型 = `*const i64`），lower 报 `E-UNSUPPORTED`「`static P` 的初值必须是常量（不能引用其它 static）」（`eval_const_expr` 的 `GlobalAddr` 分支）。
  - `static mut P: *const u8 = &(*B)[1]`（B 静态数组）→ `E-TYPE-MISMATCH`「static 初值需要 `*const u8`，却得到 `&u8`」（无 `&T → *const T` 强转）。
  - `static P: *const i64 = N`（不可变 raw-ptr static）→ 既有 `E-STATIC-NOT-SYNC`（裸指针非 `Sync`；保持，见边界）。
  - `const P: *const i64 = N` → 既有 `E-UNSUPPORTED`「不能引用其它 static」（`const` 读取路径仍不放行 static 引用；保持）。
  - 零指针初值 `static mut P: *const i64 = 0i64 as *const i64` 已可用（`GlobalInit::Zero` 路径）。
  - `static` 名出现在表达式里 = 取地址（`*const T` / `*mut T`），因此读 `static mut P: *const T` 的指针值用 `*P`、读其指向值用 `**P`（`static` 名=地址，既有语义）。
- 本轮：**顶层 `static` 初值**支持「指向不可变 static 的地址」：整取（`= N` / `= B`）与静态内常量偏移（`= &(*B)[i]` / `= &(*X).a` / `= &(*M)[1][0]` / `= &(*W)` / `= &(*N)`）；`&T → *const T` 只在 static 初值处放行。

## 2. 设计（B2-R25）

- **Checker**（`crates/l-hir/src/check.rs`）：
  - `static` 初值循环：`infer(init, Some(declared))` 后若 `actual != declared`，新增 `ptr_from_ref_coercion(actual, declared)`：`declared = *const T`（`Ptr{mutable:false, inner:T}`）且 `actual = &T`（`Ref{mutable:false, inner:T}`）→ 接受并把 `s.init.ty = Some(declared)`（**仅 static 初值**；普通 `let`/参数/返回值不自动强转 `&T → *const T`）；其他不匹配仍走 `expect`/`fallback_init_mismatch`。
- **MIR**（`crates/l-mir/src/mir.rs`）：`GlobalInit::PtrToGlobal { name: String, offset: u64 }`——指向目标 static 符号（相对起始字节偏移）。
- **Lowering**（`crates/l-mir/src/lower.rs`）：
  - `eval_static_ptr_init(init, expected, types, statics) -> Option<GlobalInit>`：仅当 `expected` 是 `*const T`：
    * `= N`（`HirExprKind::GlobalAddr { index, .. }`）：目标 static 不可变且类型 `== T` → `PtrToGlobal { name, offset: 0 }`；
    * `= &PLACE`（`HirExprKind::Unary { op: Ref, expr }`）：`static_place_offset(expr)` 求根 static + 字节偏移 + 地点类型，要求根 static 不可变、类型 `== T` → `PtrToGlobal { name, offset }`。
  - `static_place_offset`：只接受 `*STATIC`（`Unary Deref(GlobalAddr)`，根偏移 0）→ 字段（`Field`，`field_offset`）→ **常量**下标（`Index` 的 `Int`，`value < len`，`value * elem_size`）链；动态下标/其他形态 → `None`（回退通用求值报错）。
  - `static` 循环：`eval_static_ptr_init` 命中即用；否则走既有 `eval_const_expr`（`const` 读路径的 `GlobalAddr` 仍报「不能引用其它 static」；error/assert 处理不变）。
  - 未改：`eval_const_expr` 其他分支、`const` 求值、运行期 `GlobalAddr` 降级、借用/能力/域、诊断码/内建名。
- **Codegen**（`crates/l-codegen-llvm/src/emit.rs`）：`global_init_text` 的 `PtrToGlobal`：`offset == 0` → `@{name}`（配合全局类型 `ptr` → `@P = internal global ptr @N`）；`offset > 0` → `getelementptr inbounds (i8, ptr @{name}, i64 {offset})`（→ `@P = ... global ptr getelementptr inbounds (i8, ptr @B, i64 1)`）。`init_const_bytes` 加不可达臂（指针初值仅顶层 static；聚合/枚举载荷里的指针初值仍被 eval 拒绝）。

## 3. 行为（探针 + 测试；两路 `--run` exit 0）
| 初值形态 | IR | 运行期 |
|---|---|---|
| `static N: i64 = 7; static mut P: *const i64 = N` | `@P = internal global ptr @N` | `**P` = 7 |
| `static B: [u8;3]; static mut P: *const [u8;3] = B` | `@P = internal global ptr @B` | `unsafe { b = **P }` → `[104,105,33]` |
| `static mut P: *const u8 = &(*B)[1]` / `[0]` / `[2]` | `ptr getelementptr inbounds (i8, ptr @B, i64 1)` / `ptr @B` / `i64 2` | `**P` = 105 / 104 / 33（偏移 0 退化为直接 `ptr @B`） |
| `struct S{a:i64,b:i64}; static X: S`；`&(*X).a` / `&(*X).b` | `ptr @X` / `ptr getelementptr inbounds (i8, ptr @X, i64 8)` | `**P` = 3 / 4 |
| `static M: [[u8;2];2]`；`&(*M)[1][0]` | `ptr getelementptr inbounds (i8, ptr @M, i64 2)` | `**P` = 3 |
| `static W: i64 = 9; &(*W)`；`static N: i64 = 7; &(*N)` | `ptr @W` / `ptr @N` | 9 / 7 |
| 多指针并存：`P_N`/`P_A`/`P_QB`/`P_W`/`P_N2` | 各自 `ptr @…`/GEP | `**P_N + **P_A + **P_QB + **P_W + **P_N2` = 30 |
| `static mut Z: *const i64 = 0i64 as *const i64` | `zeroinitializer`（既有） | 仍可用（未使用） |
| 负例：`static P: *const u8 = &(*B)[1]`（不可变） | — | `E-STATIC-NOT-SYNC` |
| 负例：`= &N`（`&*const i64`） | — | `E-TYPE-MISMATCH`「需要 `*const i64`，却得到 `&*const i64`」（`static` 名已是地址，应写 `= N`/`= &(*N)`） |
| 负例：`const PC: *const i64 = N` | — | `E-UNSUPPORTED`「不能引用其它 static」 |
| 负例：目标 `static mut B` → `&(*B)[1]` | — | `E-UNSAFE-REQUIRED`（static mut 访问须 unsafe） |
| 负例：`&(*B)[0]` 给 `*const i64` / `= B` 给 `*const u8` / `&(*X)` 给 `*const i64` / `&(*X).a` 给 `*const u8` / `&(*X).a` 给 `*mut i64` | — | `E-TYPE-MISMATCH` |
| 负例：`static mut PS: [*const i64; 2] = [N, N]` | — | `E-UNSUPPORTED`（聚合/指针数组初值不在本轮范围） |
| 负例：`&(*B)[5]`（B 长度 3） | — | `E-INDEX-OOB`（既有常量下标检查） |

## 4. 测试（`const_strings.rs` 2→4；测试 1694→1696；bins 128）
- **`static_pointer_initializers`**：`P_N`/`P_B`/`P_B0`/`P_B1`/`P_B2`/`P_A`/`P_QB`/`P_M`/`P_W`/`P_N2`/`Z`；`main` 9 路断言（`**P_N+**P_A+**P_QB+**P_W+**P_N2` = 30、`b = **P_B` 三元素、`**P_B0/B1/B2/M`、`**P_QB`）；两路 `--run` exit 0；`--emit-ir` 断言 `@P_N = internal global ptr @N`、`@P_B = internal global ptr @B`、`@P_B1 = internal global ptr getelementptr inbounds (i8, ptr @B, i64 1)`、`@P_A = internal global ptr @X`、`@P_QB = internal global ptr getelementptr inbounds (i8, ptr @X, i64 8)`、`@P_M = internal global ptr getelementptr inbounds (i8, ptr @M, i64 2)`。
- **`static_pointer_boundaries`**：11 负例——不可变 raw-ptr static（`E-STATIC-NOT-SYNC`）、`&N`（`E-TYPE-MISMATCH`）、`const` 引用 static（`E-UNSUPPORTED`）、`static mut` 目标（`E-UNSAFE-REQUIRED`）、类型不符 ×4（元素/数组/结构体/字段/`*mut`）、指针数组初值（`E-UNSUPPORTED`）、越界（`E-INDEX-OOB`）→ 诊断码/文本断言。
- 头注释更新（R25 交付/IR/边界）；回归见台账。

## 5. 性能/H3（B2-R25 后）
`scripts\stress-h3.ps1 -Scale 1.0`（2026-12-21 13:46）：10k-fn 2.44s/180.0MB；10k-fields 0.24s/7.2MB；**100k-lines 2.30s/250.7MB**（预算 10s/2048MB）；200-deep 0.23s exit1；many-blocks-4k 0.93s/67.3MB；test 6.20s；**H3 STRESS PASSED**（硬预算下）；H3 用例无指针静态初值（只新增初值求值分支与 codegen 全局初值文本，不影响热路径/普通函数代码生成）；100k 行 R24 2.17→2.30s（噪声内）；readall 40k 不受影响（R7 边界 ~14.9s）。

## 6. precheck、门、提交（回填）
- 测试数：1694 → **1696**；诊断码 **102**；内建名 **32 行**；文法 69/95/17。
- precheck 尝试 4 通过（2026-12-21 14:10:01–14:19:14，≈552.3s；开跑 HEAD `dc46234`（B2-R24 收口；修复 AI 窗口 423–462 已收尾；D91 门中只读/待命）+R25；`cargo clean -p lanc` 清陈旧 PDB/增量后、`CARGO_INCREMENTAL=0`）：musl 0、crates 0、lanc 定向 0（68 行/**1011** passed/0 failed/1 ignored：const_strings **4**、for_borrow 4、array_elem_flags 14、checks 384/1 ignored、box_field_move 6、init_flow 10、tuple_syntax 6 等；未含 conformance 15）、clippy 0、fmt 0、evidence-counts 0。历史：尝试 1（13:57:42–14:05:14，≈452s）clippy 101「this `if` can be collapsed into the outer `match`」×1（`check.rs` static 初值强转分支）→ 合并 guard；复验见 `lower.rs` `u64→u64` 多余转换 → 去 `as u64`；尝试 2（14:05:58–14:07:27，≈89.1s）与尝试 3（14:07:51–14:08:03，≈11.6s）为**环境故障**：`link.exe` `LNK1201` 写 PDB 失败 / `LNK1285`（`target\debug\build\lanc` 下陈旧 PDB/增量产物；cargo 亦报 corrupt incremental artifact 警告）→ `cargo clean -p lanc`（清 9301 文件/1.0GiB）+ `CARGO_INCREMENTAL=0` 后恢复；非代码失败、无测试断言失败。
- **官方门尝试 1 通过（稳定树；2026-12-21 14:19:14–14:43:38，≈1463.8s；开跑 HEAD `dc46234`（B2-R24 收口；树含 R25 未提交改动；D91 门中修复 AI 只读/待命 → 窗内无提交 `dc46234..HEAD` 空）**：**exit 0 / 1696 passed / 0 failed / 6 ignored / 145 行 / 1463.8s / `QUALITY GATE PASSED` / 门后孤儿 0**；fmt 0、clippy 0、Linux musl 过；QEMU boot smoke + H1 fuzz；`const_strings` 4、`for_borrow` 4、`array_elem_flags` 14、`array_init` 2、`checks` 384/1 ignored、`box_field_move` 6、`box_heap` 5、`init_flow` 10、`tuple_syntax` 6、`tuple_struct` 2、`real_bench` 5、`conformance` 15（完整）、`grammar_contract` 5、`nll` 2、`cli` 64、`dap` 107 等；`evidence counts` 门内 `EVIDENCE COUNTS OK`。**P-51**：窗内无提交（`dc46234..HEAD` 空）→ 无需 P-51 重跑（门即稳定树）；**最终 1696 = 门 1696 + 0**（R24 1694 + `const_strings` +2）。**D91 实测**：precheck 4 次（2 次代码/clippy 修复 + 2 次环境 linker PDB 故障，`cargo clean -p lanc`+`CARGO_INCREMENTAL=0` 后恢复）+ 门 1 次；无测试断言失败/flake；门 1463.8s（清缓存后全量重建 + 负载偏高 ~24min）。
- **P-51**：窗内无提交（`dc46234..HEAD` 空）→ 无需 P-51 重跑（门即稳定树）；见上。
- 最终：**1696 = 门 1696 + 0**；**提交**：**`ed12811`**（`check.rs` + `mir.rs` + `lower.rs` + `emit.rs` 指针静态初值 + `const_strings.rs` 2→4 + `evidence-counts.json`、R25 证据、P-104、21 §337、22 GAP-28、17 GL-11a、三环 GL-11a + 状态提交）；**门后孤儿 0**；**用户 2026-12-21 约 13:5x 指示：本轮（B2-R25）结束后先暂停 → 本收口后暂停，恢复后从 B2-R26 继续**。

## 7. 边界（如实）与后续
- **边界**：不可变 `static P: *const T` 仍 `E-STATIC-NOT-SYNC`（裸指针非 Sync；`static mut` + unsafe 读是本轮形态）；`const` 初值仍不能引用 static（`const PC: *const T = N` 仍 `E-UNSUPPORTED`；需编译期地址常量表时用 `static mut`）；`*mut T` 非零初值（`&mut`/`&T`→`*mut`）不支持（`E-TYPE-MISMATCH`）；目标为 `static mut` 需 unsafe（`E-UNSAFE-REQUIRED`；构造期无法写 unsafe 语句）；`&N`（`&*const T`）不自动解引用（应写 `= N`/`= &(*N)`）；指针数组/结构体字段里的指针初值（`[*const T; N]`、`S{p: &X}`）不支持（`E-UNSUPPORTED`）；枚举载荷/嵌套聚合里的指针初值不支持；`static P: *const [T]`（未定长切片）不支持；偏移只支持静态内**常量**元素下标与字段链（动态下标需运行期 `&(*B)[i]` 地址计算——**运行期 `&(*B)[i]` 仍取 `&T`（非 `*const T`）**，本轮只放行 static 初值强转）；`&(*B)[i]` 不检查越界于运行期（常量下标由 checker 查 `E-INDEX-OOB`）；`ptr → usize` 等常量转换未测；`static` 间前向引用不支持（目标 static 必须先声明；`E-RESOLVE-UNDEFINED`）；`= &(*X).a` 对 packed/非自然对齐字段未特测；未做重定位表/符号可见性（跨目标/动态链接）验证；未做形式化常量求值等价。
- 仍缺（D90 全部 1.0 必做）：**GAP-28 余项**（位域/寄存器布局、const 泛型、`const fn` 长度位置、指针数组/聚合内指针初值、`*mut` 非零、const 内 static 地址、跨 static 前向引用）；GAP-03 余项（FnMut/FnOnce、`*r` 引用 T、自定义迭代器、OQ-U-07/08/09/线程锁 SMP）；GL-11c 余项（HashMap 其他键值/`Entry`/`for`/`try_with_capacity`、`Box<Vec<T>>` 多级方法、`Box<HashMap>`、std/async/TLS/threads、allocator/Region/PlatformSpec）；GAP-07 `validate`/EFAULT/页表/CR3/32 位 hosted-内核堆/`cap_revoke_all(domain)`/TOCTOU/DMA；GAP-25 余项（夜间 `-Hours 8`、Linux 宿主全量、多机/RSS、parser 形式等价、liveness worklist）；GAP-19/GL-04f 余项（`if let`/`while let`/`let ... else`/块表达式/元组·结构体模式 match）；GL-08/09/10、手册/dogfood/契约、COMMON-01。
- **GAP-28/GL-11a 仍 🟡（本轮补非零指针静态初值；位域、const 泛型、`const fn` 长度位置、聚合内指针初值等仍在）；GAP-03、GL-11c/GAP-30、GAP-07/25、GAP-19/GL-04f 仍 🟡；Gate-L 未过、无发布**；诊断码 **102**；测试 **1696**；文法 69/95/17；bins 128。
