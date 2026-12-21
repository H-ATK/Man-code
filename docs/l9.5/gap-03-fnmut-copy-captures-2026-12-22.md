# GAP-03：**FnMut 第一刀**——闭包内修改捕获的 `let mut` Copy 标量（`&mut` 引用捕获，写回外层局部）：`let mut n = 0; let f = || -> i64 { n = n + 1; return n }` 连续调用累积（1→2→3）；`+=`、bool 标志、`&mut n` 作实参、`if` 分支内赋值、读回外层；不改捕获/非 Copy/嵌套修改/`&dyn Fn` 边界明确；`closure_owned_capture.rs` 3→5；测试 1721→1723；H3 仍过

> 台账：**B3** `docs/l9.5/mainline-40-rounds-2026-12-21-b3.md` R7；起点 HEAD `8bc16650`（B3-R6 收口）。
> 性质：**GAP-03（P0 借用/可变性）**——B2 收口余项「FnMut/FnOnce」（闭包体内修改捕获）。B3-R7 起点实测：`let mut n = 0i64; let f = || -> i64 { n = n + 1i64; return n }` → `E-ASSIGN-IMMUTABLE`（捕获影子局部一律不可变；按值快照）；`|| -> () { n += 1i64 }` 同；`|| -> () { inc(&mut n) }` 同；`let mut on = false; || -> () { on = true }` 同。**FnOnce（体内移走捕获）仍未做**；本轮 = **FnMut 第一刀：Copy 标量捕获的「写回外层」**（`&mut` 引用捕获）。**P0/借用轮 → D91 全量门 + 完整 conformance**。
> 诊断码仍 **102**（零新码；新诊断用现有 `E-ASSIGN-IMMUTABLE`/`E-UNSUPPORTED`/`E-TYPE-MISMATCH`）；内建名仍 **32 行**；**测试 1721 → 1723（+2：`closure_owned_capture.rs` 3→5）**；bins 仍 128；文法仍 69/95/17。

## 1. 背景（GAP-03 余项：FnMut/FnOnce）

- 现状（B2-R5 闭包 owned 捕获 + B3-R6 收口）：闭包捕获一律**按值快照**（Copy）或 **move 进 env**（owned，体内只见 `&T`）；捕获影子局部在 `check_fn` 里一律 `muts.insert(cap.local, false)` → 闭包体内 `n = n + 1` 报 `E-ASSIGN-IMMUTABLE`「这个变量没有用 `let mut` 声明」；`&dt` 无 FnMut 语义。
- 目标（第一刀，可验证）：**闭包内修改外层 `let mut` Copy 标量** → 真实写回外层局部；连续调用累积（`f()` 两次 → 1、2；外层 `n` 也变 2）；不修改的捕获仍按值快照（旧语义）；非 Copy 捕获沿用旧语义/旧诊断；嵌套/`&dyn Fn` 等边界明确。

## 2. 实现（B3-R7；`crates/l-hir/src/{resolve,check}.rs`；lowering/MIR/borrow/codegen 零改动）

### 2.1 resolve：预扫描 + `&mut` 引用捕获 + body 改写
- **预扫描** `collect_mutated_names(block)`（模块级 walker `walk_block_muts`/`walk_stmt_muts`/`walk_expr_muts`/`mutated_place_root`）：
  - 收集闭包体内被写的名字：`Stmt::Assign`/`Stmt::AssignOp` 的 place 根路径（`n`、`n.f`、`n[i]` 的根）、`Expr::Unary { op: RefMut }` 的 Path 根（`&mut n`）；递归进 `if`/`while`/`for`/`for_each`/`loop`/`unsafe`/`unchecked` 的块与表达式；**不进入嵌套闭包体**（避免把栈上影子局部借给会逃逸的内层闭包）。
- **`copy_locals: HashSet<LocalId>`**：当前函数里可判定为 **Copy 标量** 的 `let` 局部——① 显式标量类型注解（`Int/Float/Bool/Char`）；② 初值为标量字面量（含 `()-Neg/Not` 包裹、`Paren`）；③ 初值为已知 Copy 标量局部的别名（`let mut m = n`）。非 Copy/无注解非字面量初值不进集合（见边界）。
- **`capture_mut_stack: Vec<HashSet<String>>`**：解析闭包时压入预扫描结果；`resolve_path_ctx` 捕获分支：`by_mut_requested = 本闭包被写名字含 name`；`ensure_capture(..., by_mut_requested)`。
- **`ensure_capture`**：`by_mut_ref = by_mut_requested && owner == k && copy_locals.contains(&source)`（**只对直接外层函数的局部 + Copy 标量**；更外层影子局部或非 Copy 一律按值快照 → 旧语义/旧诊断）；`CaptureDraft` 增 `by_mut_ref`；env 构造：`by_mut_ref` 的捕获项 = `&mut source`（`HirExprKind::Unary{RefMut, Local(source)}`），其余仍 `Local(source)`。
- **body 改写**：`resolve_path_ctx` 捕获分支在 `by_mut` 时返回 `Unary{Deref, Local(nl)}`（首次引用）；之后影子局部已插进闭包作用域 → 走「非捕获」分支，统一由 `by_mut_shadow` 检查（本闭包 drafts 里 `new_local == local && by_mut_ref`）再包 `*nl`。于是体内 `n = n + 1` → `*nl = *nl + 1`；`n += 1` → `*nl += 1`；`&mut n` → `&mut *nl`。

### 2.2 check：`&mut T` 借入捕获 + `&dyn Fn` 拒绝
- 闭包 env 类型推断：env 项类型为 `TyData::Ref { mutable: true, .. }` 时作为「借入捕获」：`env_tys.push(t); cap_tys.push(t)`（cap 局部类型 = `&mut T`；`check_fn` 里捕获局部类型来自 `cap_tys`，`place_mutability` 对 `&mut T` 局部/`*nl` 皆为可写 → `*nl = …` 通过；闭包值 env 含 `&mut` → 非 Copy）。
- `&closure as &dyn Fn` 强转：`env` 元组含 `&mut` 字段时拒绝 → `E-UNSUPPORTED`「含可变捕获（`&mut`）的闭包不能转成 `&dyn Fn`：共享引用下调用会写外层局部（FnMut 状态）；请直接调用闭包，或把 `&mut` 引用/状态放进结构体传参」。
- 未改：lowering（env 字段 load/store、`*nl` 读写、闭包直接调用复用既有机制）、MIR/borrow/codegen、诊断码/文案（除新增拒绝文案）/内建名；`verify_fn` 等。

## 3. 行为（探针 + 测试；`--run` exit 0）

| 形态（B3-R7 后） | 结果 |
|---|---|
| `let mut n = 0i64; let f = || -> i64 { n = n + 1i64; return n }; a=f(); b=f(); c=n` | a=1、b=2、c=2（闭包写回外层；连续调用累积） |
| `let mut k: i64 = id(0i64); let g = || -> i64 { k = k + 1i64; return k }` | g()=1、g()=2、k=2（显式标量注解 + 非字面量初值） |
| `let mut s: i64 = 0i64; let add = || -> () { s += 1i64 }; add()×3` | s=3（复合赋值） |
| `let mut on = false; let turn = || -> () { on = true }; turn()` | on=true（bool 标志） |
| `let mut p: i64 = 10i64; let bump = || -> () { inc(&mut p) }; bump()×2`（`fn inc(p: &mut i64)`） | p=12（`&mut n` 作实参 → `&mut *nl`） |
| `let mut q = 0i64; let step = || -> i64 { if q < 2i64 { q = q + 1i64 }; return q }` | step()×3 = 1、2、2；q=2（`if` 分支内赋值） |
| `let mut m = 0i64; let snap = || -> i64 { return m + 1i64 }; x=snap(); m=5; snap()` | x=1、snap() 仍 =1（不修改的捕获仍按值快照 = 创建时 0） |
| 嵌套只读：`let z = 5i64; let outer = || -> i64 { let inner = || -> i64 { return z + 1i64 }; return inner() }` | 6（旧语义不变） |
| 负例：`let n = 0i64; let f = || -> i64 { n = n + 1i64; return n }` | `E-ASSIGN-IMMUTABLE`「不能对不可写地点取 `&mut`：这个变量没有用 `let mut` 声明」 |
| 负例：嵌套写 `let f = || -> i64 { let g = || -> i64 { n = n + 1i64; return n }; return g() }` | `E-ASSIGN-IMMUTABLE`「这个变量没有用 `let mut` 声明」（不按 `&mut` 捕获 → 安全拒绝） |
| 负例：`let d: &dyn Fn() -> i64 = &f as &dyn Fn() -> i64`（f 含 `&mut` 捕获） | `E-UNSUPPORTED`「含可变捕获（`&mut`）的闭包不能转成 `&dyn Fn`…」 |
| 负例：`let mut s: String = …; let f = || -> () { s = string_from("b") }` | `E-TYPE-MISMATCH`「赋值的右值需要 `&String`，却得到 `String`」（非 Copy 仍按值/旧语义） |
| 负例：`let mut n = id(0i64); let f = || -> i64 { n = n + 1i64; return n }`（无标量注解、初值非字面量） | `E-ASSIGN-IMMUTABLE`「这个变量没有用 `let mut` 声明」（不判 Copy 标量） |

## 4. 测试（`crates/lanc/tests/closure_owned_capture.rs` 3→5；测试 1721→1723；bins 128）

- 新 **`fnmut_closure_mutates_captured_copy_scalars`**：正例 `--check`/`--run` 0，覆盖上表 8 组正例（计数推断/显式注解+Call 初值/`+=`/bool 标志/`&mut n` 实参/`if` 内赋值/不修改快照/嵌套只读）。
- 新 **`fnmut_closure_boundaries`**：5 负例（不可变外层 → `E-ASSIGN-IMMUTABLE`「不能对不可写地点取 `&mut`」；嵌套写 → `E-ASSIGN-IMMUTABLE`；`&dyn Fn` → `E-UNSUPPORTED`「含可变捕获」；String 赋值 → `E-TYPE-MISMATCH`「`&String`」；无注解非字面量初值 → `E-ASSIGN-IMMUTABLE`）。
- 既有 `closure_owned_capture` 3 测试（owned 捕获/`&dyn Fn`/NLL/drop）全过；回归：crates 6 个全过；`closure_owned_capture` 5、`borrow_soundness` 44、`replace_swap` 4、`const_strings` 17、`for_borrow` 4、`move_borrow` 2、`array_elem_flags` 14、`array_init` 2、`checks` 383/1 ignored、`box_heap` 7、`box_field_move` 6、`init_flow` 10、`field_moves` 3、`nll` 2、`enum_drop` 3、`partial_init` 2、`tuple_syntax` 6、`tuple_struct` 2、`real_bench` 5、`ref_container_borrow` 2、`hashmap` 5、`target32_*`、`cli` 64、`fmt` 7、`test_cmd` 26、`dap` 107 等（70 行/1082 passed/0 failed/1 ignored → 见 §5 回填）。
- `evidence-counts -Update`：bins 128、tests **1727**、ignored 6、cargo-passed **1721**、门预期 **1723** = manifest ✓。

## 5. 测试 / 门 / 提交（回填）
- 测试数：1721 → **1723**；`closure_owned_capture.rs` 3→5；诊断码 **102**；内建名 **32 行**；文法 69/95/17；bins 128。
- H3（B3-R7 后；`scripts\stress-h3.ps1 -Scale 1.0`）：10k-fn 2.25s/179.9MB；10k-fields 0.24s/4.7MB；100k-lines 2.71s/251.3MB（预算 10s/2048MB）；200-deep 0.26s exit1；many-blocks-4k 0.71s/59.0MB；H3 STRESS PASSED（硬预算）；readall 40k 约 4.2–4.3s（R7 未改验证路径；与 R6 的 3.93–4.05s 差异为负载波动）。
- precheck（D91 P0/借用轮：1 次通过）——2026-12-22 01:52:58–01:59:01（≈362.7s；开跑 HEAD `8bc16650`（B3-R6 收口）+B3-R7；`CARGO_INCREMENTAL=0`）：musl 0、crates 0、lanc 定向 0（70 行/**1082** passed/0 failed/1 ignored：closure_owned_capture **5**、l-mir/verify 20、box_heap 7、box_field_move 6、borrow_soundness 44、replace_swap 4、const_strings 17、for_borrow 4、move_borrow 2、array_elem_flags 14、array_init 2、checks 383/1 ignored、init_flow 10、tuple_syntax 6、dap 107 等；未含 conformance 15）、clippy 0、fmt 0、evidence-counts 0。
- **官方门尝试 1 通过（稳定树；2026-12-22 01:59:01–02:10:02，≈660.9s；开跑 HEAD `8bc16650`（B3-R6 收口；树含 B3-R7 未提交改动；D91 门中修复 AI 只读/待命 → 窗内无提交 `8bc16650..HEAD` 空）**：**exit 0 / 1723 passed / 0 failed / 6 ignored / 145 行 / 660.9s / `QUALITY GATE PASSED` / 门后孤儿 0**；fmt 0、clippy 0、Linux musl 过；QEMU boot smoke + H1 fuzz；`closure_owned_capture` **5**、`l-mir/verify` 20、`box_heap` 7、`box_field_move` 6、`borrow_soundness` 44、`replace_swap` 4、`const_strings` 17、`for_borrow` 4、`move_borrow` 2、`array_elem_flags` 14、`array_init` 2、`checks` 383/1 ignored、`init_flow` 10、`tuple_syntax` 6、`tuple_struct` 2、`real_bench` 5、`conformance` 15（完整）、`grammar_contract` 5、`nll` 2、`cli` 64、`dap` 107 等；`evidence counts` 门内 `EVIDENCE COUNTS OK`。**P-51**：窗内无提交（`8bc16650..HEAD` 空）→ 无需 P-51 重跑（门即稳定树）；**最终 1723 = 门 1723 + 0**（R6 1721 + `closure_owned_capture` +2）。**D91 实测**：precheck 1 次通过 + 门 1 次；无失败/flake；门 660.9s（~11.0min）。
- **P-51**：窗内无提交（`8bc16650..HEAD` 空）→ 无需 P-51 重跑（门即稳定树）；见上。
- 最终：**1723 = 门 1723 + 0**；**提交**：**`58d333fc`**（`crates/l-hir/src/{resolve,check}.rs` + `crates/lanc/tests/closure_owned_capture.rs` 3→5 + `evidence-counts.json`、B3-R7 证据、P-116、21 §349、22 GAP-03、三环 GL-04c、B3 台账 + 状态提交）；**门后孤儿 0**；**下一轮 B3-R8 自动开始**。

## 6. 边界（如实）与后续
- **本刀范围**：FnMut **仅 Copy 标量**捕获（`i64`/`u64`/`usize`/`i32`/`u8`/bool/`f64`…在 `let` 处可判定为 Copy 标量：显式标量类型注解 / 标量字面量初值（含 `()`、`-`/`!`）/ 已知 Copy 标量局部别名），写回形式：赋值 `n = …`、复合赋值 `n op= …`、`if/循环` 分支内赋值、`&mut n` 作实参；**写回外层**（引用捕获）。
- **未做/边界**：**FnOnce**（闭包体内**移走**捕获值，如 `let s: String = …; let f = || -> String { return s }` 仍旧诊断）；**非 Copy FnMut**（`String`/`Vec` 的 `s = new`/`s.push_str(…)`/`&mut` 方法调用仍按值/owned 旧语义 → 报错，无 FnMut）；**嵌套闭包**修改外层（安全拒绝）或读取 FnMut 捕获（按值捕获 `&mut T` → `E-CAP-COPY`）；**未注解且初值非标量字面量**（`let mut n = id(0i64)`）不判 Copy 标量 → 旧语义（显式 `let mut n: i64 = id(0i64)` 即可）；`&mut` 捕获的闭包不能 `&dyn Fn`/`&mut dyn Fn`（后者本就未做）；闭包值非 Copy（env 含 `&mut`）；闭包存活期间外层访问受既有借用检查（NLL）约束（`let r = n; f()` 顺序可能冲突——未单测）；**不修改**的捕获仍按值快照（`m = 5` 后闭包仍看旧值）——**与 Rust 的「不可变借用捕获」不同**（Man v1 旧语义保留）；`copy_locals` 只覆盖标量与标量别名（不含 Copy 结构体/元组/数组/枚举、参数）；`let (a,b)` 元组解构绑定不追踪；闭包返回类型仍需显式（既有语法：`|| -> T { … }`）；未做形式化。
- 仍缺（D90 全部 1.0 必做）：**GAP-03 余项**：**FnOnce**、非 Copy FnMut（String/Vec 写回/方法调用/`&mut` 方法）、`*r` 引用 T/更广自别名、自定义迭代器、`&mut` match/`if let` 绑定、OQ-U-07/08/09/线程锁 SMP；**GAP-25 余项**（readall 40k 继续——verify1 验证循环/临时槽生命周期；夜间 `-Hours 8`、Linux 宿主全量、多机/RSS、parser 形式等价、`entry_alloca` 全槽类）；**GAP-07 余项**（`validate`/EFAULT、页表/CR3、32 位 hosted/内核堆、`user_copy_*` 32 位 in-range、`cap_revoke_all(domain)`、TOCTOU/DMA）；GL-11c 余项（HashMap 其他键值/`Entry`/`for`、`Box<HashMap>` for/Entry、`try_with_capacity`、std/async/TLS/threads、allocator/Region/PlatformSpec）；GAP-28 余项；GL-04f/GAP-19 余项；GL-11a/b/d/f–k、GL-08/09/10、手册/dogfood/契约、COMMON-01。
- **GAP-03 仍 🟡**（本轮补 FnMut 第一刀:Copy 标量写回；FnOnce/非 Copy FnMut/自别名/迭代器等仍在）；GAP-25、GL-11c/GAP-30、GAP-07、GAP-28、GAP-19/GL-04f 仍 🟡；Gate-L 未过、无发布；诊断码 **102**；测试 **1723**；文法 69/95/17；bins 128。
- **落点/经验**：① 捕获语义改动要同时解决三件事——**捕获方式**（env 存值还是 `&mut` 引用）、**body 引用改写**（`n` → `*nl`：包括首次捕获路径 **与** 影子局部插入闭包作用域后的后续引用——后者容易漏：我们第一版只改首次引用，导致 `n + 1` 读成 `&mut i64` 报 `E-REF-ARITH`）、**类型/可变性**（env 项 `&mut T` 在 checker 的闭包 env 分支放行；cap 类型 `&mut T` 使 `place_mutability` 自动可写）；② `&mut` 捕获的 **soundness 闸门**：只对「直接外层函数的局部 + Copy 标量」按引用捕获（不放行影子局部 —— 否则内层闭包会借到外层栈帧的局部）；嵌套修改安全落到旧 `E-ASSIGN-IMMUTABLE`；`&dyn Fn` 共享引用下可变捕获会别名 → 显式拒绝；③ `copy_locals` 用 AST 可判定条件（标量注解/标量字面量/别名）避免 resolver 需要类型表——非 Copy 与不可判定情形保持旧语义，**不产生新的错误类型**；④ 测试里注意 Man 语法：闭包返回类型**必须显式**（`|| -> i64 { … }`）、无分号（换行分隔）；⑤ 正例里「不修改捕获仍快照」要写出来：它是旧语义的保留（`m=5` 后 `snap()` 仍 1），别按 Rust 直觉写错；⑥ 边界负例要钉住：不可变外层 → `E-ASSIGN-IMMUTABLE`（`&mut` 不可写地点）、嵌套写、`&dyn Fn`、非 Copy、无注解非字面量初值。

## 7. 备注
- 同轮未动 lowering/borrow（`&mut` 引用的读写、`&mut *nl` 重借、闭包 env 字段 load 均复用既有路径）；readall 无闭包 → 性能不受影响；未做 FnOnce/非 Copy FnMut（下一刀候选：用 `&mut` 捕获 + 体内的「移出」需要把闭包标成 FnOnce/调用后失效，涉及 move/borrow 语义与闭包值 move 规则，单独设计）。
