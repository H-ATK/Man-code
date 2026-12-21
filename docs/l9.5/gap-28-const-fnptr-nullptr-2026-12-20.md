# GAP-28/GL-11a `const` 函数指针常量 + 零指针常量读取——`const F: fn(..) -> R = inc`（含别名/非捕获闭包/static 初值/指针数组/实参；读作 `Rvalue::FnAddr` → `@l.<name>`）；`const Z: *const T = 0i64 as *const T` 读取 → `Rvalue::NullPtr`（`null`）；`const_strings.rs` 10→13；测试 1702→1705；H3 仍过

> 台账：**B2** `docs/l9.5/mainline-40-rounds-2026-12-20-b2.md` R28；起点 HEAD `e51ccaa`（B2-R27 收口）。
> 性质：**GL-11a/GAP-28（编译期/静态）**——续 R25–R27 指针/函数指针静态初值：R26 支持 static 函数指针表，R27 支持 const 指针常量，但 **`const` 函数指针常量**（`const F: fn(..) -> R = inc`）仍报 `E-UNSUPPORTED`「必须是常量」；**零指针常量读取**（`const Z: *const T = 0i64 as *const T` 后 `let p = Z`）仍 `E-UNSUPPORTED`「类型目前不能在函数体里读取」。本轮补齐：const 函数指针（直接函数名/一层别名/非捕获闭包/static 初值/数组元素/实参）+ 零指针常量读（`Rvalue::NullPtr` → `null`）。**含新 Rvalue 形状（`NullPtr`）→ codegen 轮 → D91 全量门 + 完整 conformance**。
> 诊断码仍 **102**（零新码）；内建名仍 **32 行**；**测试 1702 → 1705（+3：`const_strings.rs` 10→13）**；bins 仍 128；文法仍 69/95/17。

## 1. 背景（GAP-28 余项「fn 指针常量」「零指针常量读取」）

- 现状实测（R27 收口后）：
  - `fn inc(x: i64) i64 { … }`；`const F: fn(i64) -> i64 = inc` → `E-UNSUPPORTED`「`const F` 的初值必须是常量（必须是常量）」（const 校验/读取走 `eval_const_expr`，`FnRef` 落 `_ => 必须是常量`；`const_value_rvalue` 无 `TyData::Fn` 分支）。
  - `const Z: *const i64 = 0i64 as *const i64` 可声明（校验过，`Zero`），但 `let p: *const i64 = Z` → `E-UNSUPPORTED`「`const Z` 的类型目前不能在函数体里读取（…指针…）」。
  - R26/R27 已支持 static 函数指针表（`[fn(..) -> R; N] = [f, g]`）、const 指针常量（`const P: *const T = N` / `&(*B)[i]`）；运行期 `let p: fn(..) = inc; p(41)` 正常；指针比较 `p == z` 与 `as` 转换正常。
- 本轮：`const F: fn(..) -> R = <函数名 | 一层别名 | 非捕获闭包>`；读取 → 运行期函数指针（`Rvalue::FnAddr { fn_id }` → `@l.<name>`）；可作 `static mut` 初值、函数指针数组元素、函数实参；`const Z: *const T = 0i64 as *const T` 读取 → `Rvalue::NullPtr`（`null`），可与 `0i64 as *const T`/其他零指针常量比较、传给参数。

## 2. 设计（B2-R28）

- **MIR**（`crates/l-mir/src/mir.rs`）：新增 `Rvalue::NullPtr`（零指针常量读；ptr 类型）。
  - 同步站点：`emit.rs` `Rvalue::NullPtr => ("null", "ptr")`；`print.rs` → `null`；`verify.rs`（`rvalue_ty` 返回 `None` 与 `FnAddr`/`GlobalAddr` 同；操作数收集 `{}`）；`dce.rs` 两处纯值列表；`crates/l-borrow/src/check.rs` 两处（`collect_operands` / `collect_refs`）；`crates/l-borrow/src/move_check.rs`（纯值不产生 move/借用 arm）。
- **Lowering**（`crates/l-mir/src/lower.rs`）：
  - const 校验循环与 `lower_const`：`*const T` **或** `fn(..) -> R` 类型都走 `eval_static_init`（与 static 同源）；其他 const 仍 `eval_const_expr`。
  - `const_value_rvalue`：`TyData::Ptr { mutable: false, .. }` 分支新增 `GlobalInit::Zero => Some(Rvalue::NullPtr)`；新增 `TyData::Fn { .. }` 分支：`GlobalInit::FnPtr { fn_id }` → `Rvalue::FnAddr { fn_id: l_hir::FnId(*fn_id) }`。
  - `eval_static_init` 的 `fn(..)` 分支：除 `HirExprKind::FnRef(id)` 外，新增 `HirExprKind::Const(id)` → 取该 const 的初值（**一层**：`c.value` 是 `FnRef`）→ `FnPtr`（`const G = F` / `static mut SF = F` / `[F, dec]`；更长的常量链不展开，边界）；非捕获闭包在 checker/resolve 后已是 `FnRef`（const 中无捕获环境），自然走同一路径。
  - 未改 `eval_const_expr`（const 读进 const 表达式仍拒）；static 聚合递归（R26）；指针 const 读取（R27）；借用/能力/域、诊断码/内建名。

## 3. 行为（探针 + 测试；两路 `--run` exit 0）
| 形态 | 说明 |
|---|---|
| `const F: fn(i64) -> i64 = inc`；`p = F; p(41)` | 42；IR `ptr @l.inc` |
| `const G: fn(i64) -> i64 = F`；`p = G; p(41)` | 42（一层别名） |
| `const C: fn(i64) -> i64 = |x: i64| -> i64 { return x + 1i64 }`；`p = C` | 42（非捕获闭包） |
| `static mut SF: fn(i64) -> i64 = F`；`unsafe { p = *SF }` | 42；IR `@SF = internal global ptr @l.inc` |
| `static T: [fn(i64) -> i64; 2] = [F, dec]`；`(*T)[0/1]` | inc/dec；IR `[2 x ptr] [ptr @l.inc, ptr @l.dec]` |
| `fn apply(f: fn(i64) -> i64, x: i64) i64`；`apply(F, 41)` | 42（函数实参） |
| `const Z: *const i64 = 0i64 as *const i64`；`let p = Z`；`p == (0i64 as *const i64)`；`p == Z`；`*const u8` 同理 | 空指针读取；IR `store ptr null`、`icmp eq ptr` |
| 负例：`const F: fn() -> i64 = inc`（签名不符）/ `= 5i64` / `= &inc` | `E-TYPE-MISMATCH` |
| 负例：`const H: fn(i64) -> i64 = G`（G=F，两层以上别名） | `E-UNSUPPORTED` |
| 负例：`const Z: *const i64 = 0i64`（int 非指针） | `E-TYPE-MISMATCH` |
| 负例：`static mut SF: fn(i64) -> i64 = 5i64`；`[F, 5i64]` | `E-TYPE-MISMATCH` |
| 负例：`const Z: *mut i64 = 0i64 as *mut i64` 读取 | `E-UNSUPPORTED`（仅 `*const` 零指针常量可读；`*mut` const 仍边界） |

## 4. 测试（`const_strings.rs` 10→13；测试 1702→1705；bins 128）
- **`const_fn_pointer_constants`**：`inc`/`dec`；`F`/`G`/`C`/`SF`/`T`；`apply`；`main` 7 路断言（`F`/`G`/`C`/`*SF`/`(*T)[0/1]`/`apply(F,41)`）；两路 `--run` exit 0；`--emit-ir` 断言 `@SF = internal global ptr @l.inc`、`@T = internal constant [2 x ptr] [ptr @l.inc, ptr @l.dec]`、`ptr @l.inc`。
- **`const_null_pointer_reads`**：`Z`/`ZU`；`is_null_i64(p)` 参数传零指针；`let p = Z`；`p == (0i64 as *const i64)`；`p == Z`；`*const u8` 零指针比较；`main` 3 路断言；两路 `--run` exit 0；`--emit-ir` 断言 `store ptr null`、`icmp eq ptr`。
- **`const_fn_pointer_and_null_boundaries`**：8 负例（签名不符、int 初值、两层别名 `E-UNSUPPORTED`、`*mut` 零指针读 `E-UNSUPPORTED`、`= 0i64` 非指针、static fn 初值 int、数组元素 int、`= &inc`）；R27 `const_pointer_boundaries` 的 `n7` 改为 `*mut` 零指针读取（`*const` 零指针读已由 R28 支持）。
- 头注释更新（R28 交付/IR/边界）；回归见台账。

## 5. 性能/H3（B2-R28 后）
`scripts\stress-h3.ps1 -Scale 1.0`（2026-12-21 19:36）：10k-fn 3.00s/182.1MB；10k-fields 0.30s/4.7MB；**100k-lines 3.18s/249.9MB**（预算 10s/2048MB；负载偏高）；200-deep 0.29s exit1；many-blocks-4k 1.15s/66.4MB；test 7.99s；**H3 STRESS PASSED**（硬预算下）；H3 用例无 const 函数指针/零指针常量（只新增 const 初值求值分支与 `Rvalue::NullPtr` 发射，不影响热路径/普通代码生成）；100k 行 R27 3.11→3.18s（负载噪声，仍远低于 10s 预算）；readall 40k 不受影响（R7 边界 ~14.9s）。

## 6. precheck、门、提交（回填）
- 测试数：1702 → **1705**；诊断码 **102**；内建名 **32 行**；文法 69/95/17。
- precheck 尝试 1 通过（2026-12-21 19:38:35–19:45:18，≈402.4s；开跑 HEAD `e51ccaa`（B2-R27 收口；修复 AI 窗口 423–462 已收尾、待命；D91 门中只读/待命）+R28；`CARGO_INCREMENTAL=0`）：musl 0、crates 0、lanc 定向 0（68 行/**1020** passed/0 failed/1 ignored：const_strings **13**、for_borrow 4、array_elem_flags 14、checks 382+1 ignored、box_field_move 6、init_flow 10、tuple_syntax 6、dap 107 等；未含 conformance 15）、clippy 0、fmt 0、evidence-counts 0；无重试/无失败。
- **官方门尝试 1 通过（稳定树；2026-12-21 19:45:18–19:59:04，≈826.1s；开跑 HEAD `e51ccaa`（B2-R27 收口；树含 R28 未提交改动；D91 门中修复 AI 只读/待命 → 窗内无提交 `e51ccaa..HEAD` 空）**：**exit 0 / 1705 passed / 0 failed / 6 ignored / 145 行 / 826.1s / `QUALITY GATE PASSED` / 门后孤儿 0**；fmt 0、clippy 0、Linux musl 过；QEMU boot smoke + H1 fuzz；`const_strings` 13、`for_borrow` 4、`array_elem_flags` 14、`array_init` 2、`checks` 382+1 ignored、`box_field_move` 6、`box_heap` 5、`init_flow` 10、`tuple_syntax` 6、`tuple_struct` 2、`real_bench` 5、`conformance` 15（完整）、`grammar_contract` 5、`nll` 2、`cli` 64、`dap` 107 等；`evidence counts` 门内 `EVIDENCE COUNTS OK`。**P-51**：窗内无提交（`e51ccaa..HEAD` 空）→ 无需 P-51 重跑（门即稳定树）；**最终 1705 = 门 1705 + 0**（R27 1702 + `const_strings` +3）。**D91 实测**：precheck 1 次 + 门 1 次；无测试失败/flake；门 826.1s（~13.8min）。
- **P-51**：窗内无提交（`e51ccaa..HEAD` 空）→ 无需 P-51 重跑（门即稳定树）；见上。
- 最终：**1705 = 门 1705 + 0**；**提交**：**`9c58df4d`**（`mir.rs` + `lower.rs` + `print.rs` + `verify.rs` + `dce.rs` + l-borrow `check.rs`/`move_check.rs` + `emit.rs` + `const_strings.rs` 10→13 + `evidence-counts.json`、R28 证据、P-107、21 §340、22 GAP-28、17 GL-11a、三环 GL-11a + 状态提交）；**门后孤儿 0**；**下一轮 B2-R29 自动开始**。

## 7. 边界（如实）与后续
- **边界**：`*mut` 零指针常量（`0i64 as *mut T`）读取仍 `E-UNSUPPORTED`（仅 `*const`）；两层以上常量别名（`const H = G; const G = F`）不展开（`E-UNSUPPORTED`）；捕获环境的闭包（非常量捕获）不能作 const 函数指针（const 中无局部可捕获；引用 static 的闭包是否算捕获未单测）；`dyn Fn`/trait object 常量不支持；函数指针常量作常量表达式运算（比较/转换 `as usize`）不支持；const 聚合里的函数指针/指针（`const FS: [fn(..); 2]`、`const S { f: fn(..) }`）不支持；`const F = F` 自引用未测（应报错）；`fn` 指针常量在 `const fn` 内使用不支持；`static` 前向引用不支持；跨目标/动态链接重定位、`ptr→usize` 常量转换、packed 字段未测；H3 无覆盖；未做形式化常量求值等价。
- 仍缺（D90 全部 1.0 必做）：**GAP-28 余项**（位域/寄存器布局、const 泛型、`const fn` 长度位置、`*mut` 非零/`*mut` 零指针读、`static` 前向引用、枚举内指针、闭包/条件函数指针初值、const 指针/函数指针聚合、const fn 内 const 指针、两层以上常量别名）；GAP-03 余项（FnMut/FnOnce、`*r` 引用 T、自定义迭代器、OQ-U-07/08/09/线程锁 SMP）；GL-11c 余项（HashMap 其他键值/`Entry`/`for`/`try_with_capacity`、`Box<Vec<T>>` 多级方法、`Box<HashMap>`、std/async/TLS/threads、allocator/Region/PlatformSpec）；GAP-07 `validate`/EFAULT/页表/CR3/32 位 hosted-内核堆/`cap_revoke_all(domain)`/TOCTOU/DMA；GAP-25 余项（夜间 `-Hours 8`、Linux 宿主全量、多机/RSS、parser 形式等价、liveness worklist）；GAP-19/GL-04f 余项（`if let`/`while let`/`let ... else`/块表达式/元组·结构体模式 match）；GL-08/09/10、手册/dogfood/契约、COMMON-01。
- **GAP-28/GL-11a 仍 🟡（本轮补 const 函数指针常量与零指针常量读取；位域、const 泛型、`const fn` 长度位置、`*mut` 非零、static 前向引用、枚举内指针等仍在）；GAP-03、GL-11c/GAP-30、GAP-07/25、GAP-19/GL-04f 仍 🟡；Gate-L 未过、无发布**；诊断码 **102**；测试 **1705**；文法 69/95/17；bins 128。
