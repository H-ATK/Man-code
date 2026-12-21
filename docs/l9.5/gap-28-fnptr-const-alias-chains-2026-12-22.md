# GAP-28/GL-11a：**函数指针常量值全链 + `const fn` 内/返回函数指针值 + `const` 指针别名链**（任意深度别名 `F←G←H←K`、`const fn pick(...) fn(..)->..`、`pick(inc, dec, 1)`、`const fn` 内 `let f: fn(..) = inc`、`P←Q←R` 指针别名作 `static`/读）——`const_strings.rs` 17→18；测试 1729→1730；H3 仍过；**枚举载荷内函数指针仍拒**（恢复边界）、`const fn` 内**经函数指针调用**仍拒

> 台账：**B3** `docs/l9.5/mainline-40-rounds-2026-12-21-b3.md` R12；起点 HEAD `ab90e0aa`（B3-R11 收口）。
> 性质：**GAP-28 / GL-11a（编译期/静态）**——B2-R28 边界：`const F: fn(..) -> R = inc`、一层别名 `const G = F` 可用；**两层以上常量别名（`H = G`，`G = F`）→ `E-UNSUPPORTED`**（`lower.rs::eval_static_init` 只展开一层 `Const→FnRef`；`eval_const_expr` 根本没有 `FnRef` 臂 → `const fn` 里函数指针值/返回、`const fn` 内 `let f: fn(..) = inc`、`const fn` 返回函数指针的 `const` 初值都报「必须是常量」）；B2-R27 边界：`const Q: *const T = P` 一层别名可用、指针别名链「常量链不展开」。本轮把这三类**链/值**打通；**规则/诊断码/文案零新增**（仍用 `E-UNSUPPORTED`/`E-TYPE-MISMATCH`）。**非 P0 轮 → 仍跑完整 precheck + 全量门 + 完整 conformance**（与 B3-R3/R4 一致）。
> 诊断码仍 **102**（零新码）；内建名仍 **32 行**；**测试 1729 → 1730（+1：`const_strings.rs` 17→18）**；bins 仍 128；文法仍 69/95/17。

## 1. 背景（B2-R27/R28 的链长边界）

- B2-R28（函数指针常量）：`const F: fn(i64) -> i64 = inc`、`const G = F`（一层）、非捕获闭包、`static mut SF`、`[F, dec]`、`apply(F, 41)` 可用。**边界**：`const H = G`（两层）→ `E-UNSUPPORTED`「必须是常量」。
- B2-R27（指针常量）：`const P: *const T = N` / `&(*B)[i]` / `&(*X).a`、`const Q: *const T = P`（一层）可用；指针别名链「常量链不展开」。读 `const` 指针进 `const` 初值链仍不支持。
- 本轮起点实测（R12 前）：
  - `const F = inc; const G = F; const H = G; p = H` → `E-UNSUPPORTED`「`const H` 的初值必须是常量（必须是常量）」；
  - `const fn pick(x: i64) fn(i64) -> i64 { if x > 0 { return inc } return dec }` + `const P = pick(1i64)` → 同上；
  - `const fn pick(f: fn(..) -> .., g: fn(..) -> .., which) fn(..) -> .. { return f }` + `pick(inc, dec, 1)` → 同上；
  - `const fn` 内 `let f: fn(..) = inc` → 同上；
  - `const P_N: *const i64 = N; const Q = P_N; const R = Q; static mut SP: *const i64 = R` / `q = R` → 同上；
  - 环 `const A: fn = B; const B: fn = A` → `E-UNSUPPORTED`（循环引用）；`const fn cf(f: fn) i64 { return f(1) }` → `E-UNSUPPORTED`（函数调用不是常量）——这两条**保持**。

## 2. 实现（B3-R12；`crates/l-mir/src/lower.rs` 单文件；resolver/checker/MIR 形状/codegen/诊断码/文案零改动）

1. **`resolve_const_alias(expr, consts, err_span) -> Result<&HirExpr, (Span,String)>`**（新辅助，`eval_static_init` 之前）：沿 `HirExprKind::Const(id)` 链走到非 `Const` 的初值表达式；**带环/深度保护**（`seen` 命中 → 「`const` 之间存在循环引用」；≥64 层 → 「`const` 引用链过深」）；未知 const → 错误。
2. **`eval_static_init` 函数指针分支**：`if matches!(expected, Ty::Fn {..})` → `resolve_const_alias` 后若为 `HirExprKind::FnRef(id)` → `GlobalInit::FnPtr { fn_id: id.0 }`（任意深度别名；替代原来「直接 FnRef / 一层 Const→FnRef」）。非 FnRef（如 `const fn` 调用返回函数指针）落到后面通用求值（`eval_const_expr` 的 `Call`/新 `FnRef` 臂）。
3. **`eval_static_init` 指针分支**：`if matches!(expected, Ty::Ptr {..})` → `resolve_const_alias` 后 `eval_static_ptr_init(target, …)`（任意深度 `P←Q←R` 别名；原为「直接 expr / 一层 Const」）。
4. **`eval_const_expr` 新增 `HirExprKind::FnRef(id)` 臂**：`expected` 是 `TyData::Fn {..}` → `Ok(GlobalInit::FnPtr { fn_id: id.0 })`；否则 `Err("函数名只能用作函数指针常量值")`。→ 让 `const fn` 的实参求值（`pick(inc, dec, 1)`）、局部帧（`let f: fn(..) = inc`）、`return f/inc`、以及 `const P = pick(1i64)`（`Call` → `eval_const_fn_body` → 返回 `FnPtr`）全部打通；运行期读仍走 `const_value_rvalue` 的 `TyData::Fn + GlobalInit::FnPtr → Rvalue::FnAddr`（B2-R28 已有，未改）。
5. **枚举载荷边界恢复**：`eval_const_enum_variant` 新增 `const_init_has_fn_ptr` 守卫（递归 Aggregate）→ 枚举载荷里出现函数指针初值仍 `E-UNSUPPORTED`「枚举载荷里的函数指针初值暂不支持（可放进结构体/数组/`static`）」。原因：函数指针常量值现在可求值，而枚举载荷按字节数组落盘（`init_const_bytes`）编码不了函数指针重定位——与字符串载荷（`const_init_has_str`）/指针载荷（`GlobalAddr` 直接拒）同一边界；**既有 `static_pointer_and_fn_aggregate_boundaries::n5_enum_payload_fn` 因此保持 E-UNSUPPORTED**（若不加守卫该负例会静默变成可编译 → 测试抓住）。
6. **未改**：`static_place_offset`/`eval_static_ptr_init`（B2-R25/R27 逻辑）、`const_value_rvalue`/`const_field_operand`（B2-R28 FnAddr 读取）、checker 类型规则、`const fn` 求值器（`eval_const_call`/`eval_const_fn_body`/frames/fuel 环上限）、codegen `fn_symbol`/全局初值、诊断码/文案。

## 3. 行为（探针 + 测试；`--run` 0）

| 形态（B3-R12 后） | 结果 |
|---|---|
| `const F: fn(i64) -> i64 = inc; const G = F; const H = G; p = H` | 可用（任意深度别名；`p(41)=42`） |
| `static mut SF: fn(i64) -> i64 = H`（三层别名）/`[H, dec]`/`apply(H, 41)` | 可用（IR `ptr @l.inc` / `[2 x ptr] [ptr @l.inc, ptr @l.dec]`） |
| `const fn pick(x: i64) fn(i64) -> i64 { if x > 0 { return inc } return dec }` + `const P = pick(1i64)`/`Q = pick(0i64)` | 可用（`P(41)=42`、`Q(43)=42`） |
| `const fn pick2(f: fn(..) -> .., g: fn(..) -> .., which) fn(..) -> .. { if which > 0 { return f } return g }` + `pick2(H, dec, 1)`/`(…, 0)` | 可用（返回函数指针实参） |
| `const fn local_fn() i64 { let f: fn(..) = inc; return 1i64 }` + `const LOCAL = local_fn()` | 可用（`const fn` 内函数指针局部） |
| `const P_N: *const i64 = N; const P_Q = P_N; const P_R = P_Q; q = P_R; static mut SP: *const i64 = P_R; *q / *(*SP)` | 可用（任意深度指针别名链；读 7i64） |
| 负例：环 `const A: fn = B; const B: fn = A` | `E-UNSUPPORTED`「`const` 之间存在循环引用」 |
| 负例：`const fn cf(f: fn(..) -> ..) i64 { return f(1i64) }` + `const X = cf(inc)` | `E-UNSUPPORTED`（函数调用不是常量；**`const fn` 内经函数指针调用**仍不支持） |
| 负例：`const A: *const i64 = B; const B: *const i64 = A` | `E-UNSUPPORTED`「循环引用」 |
| 负例：枚举载荷函数指针 `enum E { F(fn(i64) -> i64) }; static X: E = E::F(inc)` | `E-UNSUPPORTED`（枚举载荷编码不了；保持 B2-R26/R28 边界） |

## 4. 测试（`crates/lanc/tests/const_strings.rs` 17→18；测试 1729→1730；bins 128）

- 新 **`const_fn_pointer_alias_chains_and_const_fn_values`**：正例 `--check`/`--run` 0 + IR 断言（`@SF = internal global ptr @l.inc`、`@T = internal constant [2 x ptr] [ptr @l.inc, ptr @l.dec]`、`ptr @l.dec`），覆盖上表 6 组正例（别名链 `F←G←H←K`、`const fn` 返回函数指针、`pick2` 实参/返回、`const fn` 局部函数指针、指针别名链 `P_N←P_Q←P_R` 作 static/读/解引用）。
- **`const_fn_pointer_and_null_boundaries`** 更新：原 `n3_fn_chain2`（`H = G` → `E-UNSUPPORTED`）**转正**（移入新正例）；改为 `n3_fn_alias_cycle`（环 → `E-UNSUPPORTED`）与 `n3b_constfn_fnptr_call`（`const fn` 内经函数指针调用 → `E-UNSUPPORTED`）；其余 n1/n2/n4/n5/n6/n7/n8 保持。
- 既有 `const_fn_pointer_constants`、`const_pointer_constants`、`const_null_pointer_reads`、`static_pointer_and_fn_aggregate_boundaries`（含 n5 枚举载荷函数指针、n6 枚举载荷指针）、`static_mut_pointer_initializers`、`static_forward_references` 等 17 测试全过；头注释更新（B3-R12 段）。
- 回归：crates 6 个全过；`borrow_soundness` 44、`replace_swap` 4、**`const_strings` 18**、`for_borrow` 4、`move_borrow` 2、`array_elem_flags` 14、`array_init` 2、`checks` 384/1 ignored、`box_heap` 7、`box_field_move` 6、`init_flow` 10、`field_moves` 3、`nll` 2、`enum_drop` 3、`partial_init` 2、`tuple_syntax` 6、`tuple_struct` 2、`real_bench` 5、`closure_owned_capture` 6、`ref_container_borrow` 2、`hashmap` 5、`target32_*`、`cli` 64、`fmt` 7、`test_cmd` 26、`dap` 107 等（70 行/1089 passed/0 failed/1 ignored → 见 §5 回填）。
- `evidence-counts -Update`：bins 128、tests **1734**、ignored 6、cargo-passed **1728**、门预期 **1730** = manifest ✓。

## 5. 测试 / 门 / 提交（回填）
- 测试数：1729 → **1730**；`const_strings.rs` 17→18；诊断码 **102**；内建名 **32 行**；文法 69/95/17；bins 128。
- H3（B3-R12 后；`scripts\stress-h3.ps1 -Scale 1.0`）：10k-fn 1.67s/181.4MB；10k-fields 0.23s/4.7MB；100k-lines 2.10s/257.8MB（预算 10s/2048MB）；200-deep 0.24s exit1；many-blocks-4k 0.47s/51.4MB；H3 STRESS PASSED（硬预算）。
- precheck（D91 非 P0 轮→完整 precheck：1 次通过）——2026-12-22 04:19:41–04:25:27（≈346.0s；开跑 HEAD `ab90e0aa`（B3-R11 收口）+B3-R12；`CARGO_INCREMENTAL=0`）：musl 0、crates 0、lanc 定向 0（70 行/**1089** passed/0 failed/1 ignored：`const_strings` **18**、`checks` 384/1 ignored、l-mir/verify 24、closure_owned_capture 6、box_heap 7、box_field_move 6、borrow_soundness 44、replace_swap 4、for_borrow 4、move_borrow 2、array_elem_flags 14、array_init 2、init_flow 10、tuple_syntax 6、dap 107 等；未含 conformance 15）、clippy 0、fmt 0、evidence-counts 0（含 B2 台账 `const_strings` 声明迁 18）。
- **官方门尝试 1 通过（稳定树；2026-12-22 04:25:27–04:36:36，≈667.8s；开跑 HEAD `ab90e0aa`（B3-R11 收口；树含 B3-R12 未提交改动；D91 门中修复 AI 只读/待命 → 窗内无提交 `ab90e0aa..HEAD` 空）**：**exit 0 / 1730 passed / 0 failed / 6 ignored / 145 行 / 667.8s / `QUALITY GATE PASSED` / 门后孤儿 0**；fmt 0、clippy 0、Linux musl 过；QEMU boot smoke + H1 fuzz；`const_strings` **18**、`checks` 384/1 ignored、`l-mir/verify` 24、`closure_owned_capture` 6、`box_heap` 7、`box_field_move` 6、`borrow_soundness` 44、`replace_swap` 4、`for_borrow` 4、`move_borrow` 2、`array_elem_flags` 14、`array_init` 2、`init_flow` 10、`tuple_syntax` 6、`tuple_struct` 2、`real_bench` 5、`conformance` 15（完整）、`grammar_contract` 5、`nll` 2、`cli` 64、`dap` 107 等；`evidence counts` 门内 `EVIDENCE COUNTS OK`。**P-51**：窗内无提交（`ab90e0aa..HEAD` 空）→ 无需 P-51 重跑（门即稳定树）；**最终 1730 = 门 1730 + 0**（R11 1729 + `const_strings` +1）。**D91 实测**：precheck 1 次通过 + 门 1 次；无失败/flake；门 667.8s（~11.1min）。
- **P-51**：窗内无提交（`ab90e0aa..HEAD` 空）→ 无需 P-51 重跑（门即稳定树）；见上。
- 最终：**1730 = 门 1730 + 0**；**提交**：**`775edf40`**（`crates/l-mir/src/lower.rs` + `crates/lanc/tests/const_strings.rs` 17→18 + `evidence-counts.json`、B2 台账 `const_strings` 声明迁 18、B3-R12 证据、P-121、21 §354、22 GAP-28、三环 GL-11a、B3 台账 + 状态提交）；**门后孤儿 0**；**下一轮 B3-R13 自动开始**。

## 6. 边界（如实）与后续
- **本轮范围**：`const` 函数指针别名链任意深度（`FnRef` 起点）；`const fn` 内函数指针值：实参、局部 `let`、`return`/返回函数指针；`const fn` 返回值作 `const` 初值（`const P = pick(...)`）；`const` 指针别名链任意深度（`P←Q←R`）作 static/数组/读。环/≥64 层 → E-UNSUPPORTED（循环引用/过深）。
- **未做/边界**：**`const fn` 内经由函数指针调用**（`f(1)`；即使 `f` 是 `inc` 或 `const fn` 指针）仍 `E-UNSUPPORTED`「函数调用不是常量」——求值器只直接展开 `HirCallee::Fn` 的 `const fn`；`const fn` 内对函数指针做比较/`as`/存进聚合/从聚合取（`[f][0]`）等值运算未支持（`const_init_has_fn_ptr`/`const_init_has_str` 边界外仅内存/传递；未测）；**枚举载荷内函数指针**仍拒（字节落盘编码不了）；枚举载荷内指针仍拒；`static`/结构体/数组里的函数指针常量值已支持（B2-R26/R28 + 本轮别名链）；非捕获闭包作常量值（`const C = |x| ..`）仍走既有路径（未变）；`const fn` 递归/fuel/循环预算未变；`const` 聚合里的指针（`const PS: [*const T; 2]`）仍不支持（B2-R27 边界未动）；函数名作非函数指针类型常量值 → 错误（新 `FnRef` 臂的 else）；未做形式化。
- 仍缺（D90 全部 1.0 必做）：**GAP-28 余项**：位域/寄存器布局（OQ-U-05）、const 泛型（OQ-U-06）、`const fn` 长度位置、`static` 前向引用余项、枚举内指针/函数指针（载荷编码）、闭包/条件函数指针初值、`const fn` 内 const 指针/函数指针**调用**、两层以上别名（本轮已做函数指针/指针；其他常量链类型如 `&str` 别名链？见下）、字符串/非零指针静态初值余项；**GAP-25 余项**（readall 继续——liveness `transfer` 的 79 Rc 克隆/chunk 拷贝、临时槽生命周期、moves/dce；夜间 `-Hours 8`、Linux 宿主全量、多机/RSS、parser 形式等价、`entry_alloca` 全槽类）；**GAP-03 余项**：FnOnce、方法调用自动判写、`*r` 引用 T/更广自别名、自定义迭代器、`&mut` match/`if let` 绑定、OQ-U-07/08/09/线程锁 SMP；**GAP-07 余项**：映射/权限/页表校验、`cap_revoke_all(domain)`、`validate`/EFAULT、故障处理、TOCTOU、页表隔离/CR3、CoW/在途 DMA、MMIO 解映射、跨包域检查、syscall 边界自动转换、checked 字节级/批量/多架构变体、`user_slice_addr`（**已完成于新批 R13，见 `user_overlap_addr.rs`；22 行「仍缺」列表部分陈旧，待清理**）、32 位目标、重叠检测（同前：R13 已做 user_copy 重叠；单元素 checked 同址良性不判）；GL-11c 余项（HashMap 其他键值/`Entry`/`for`、`Box<HashMap>` for/Entry、`try_with_capacity`、std/async/TLS/threads、allocator/Region/PlatformSpec）；GL-04f/GAP-19 余项；GL-11a/b/d/f–k、GL-08/09/10、手册/dogfood/契约、COMMON-01。
- **GAP-28 仍 🟡**（本轮补函数指针/指针常量别名链 + `const fn` 函数指针值；位域/const 泛型/const fn 长度位置/枚举内指针/函数指针调用等仍在）；GAP-25、GAP-03、GL-11c/GAP-30、GAP-07、GAP-19/GL-04f 仍 🟡；Gate-L 未过、无发布；诊断码 **102**；测试 **1730**；文法 69/95/17；bins 128。
- **落点/经验**：① `const` 链展开在 `eval_static_init` 里是「一层 `Const→目标`」写死的（B2-R27/R28 边界）；要支持任意深度就抽 `resolve_const_alias`（带环/深度保护），同一份链逻辑复用到函数指针与指针两个分支；② `eval_const_expr` 缺 `FnRef` 臂是「`const fn` 里函数指针值」全部失败的根因——补一个臂（带 expected 类型守卫）后实参/局部/返回/`const` 初值全都通；③ **放大能力时先查旧边界测试**：加 `FnRef` 臂后枚举载荷 `E::F(inc)` 从「必然失败」变成「求值成功」→ 旧边界测试 `n5_enum_payload_fn` 立刻失败；枚举载荷按字节数组落盘编码不了重定位 → 在 `eval_const_enum_variant` 加 `const_init_has_fn_ptr` 守卫恢复边界（与 `const_init_has_str` 同形）；④ 探针语法要点：Man 函数声明返回类型**不带 `->`**（`fn inc(x: i64) i64`），而函数指针类型是 `fn(i64) -> i64`；`static mut SP: *const i64` 解引用要 `*(*SP)`（`SP` 是 `*mut *const i64`）；⑤ 环（`A=B; B=A`）走 `resolve_const_alias` 的 `seen` → 报「循环引用」；`eval_const_expr` 的旧环检测（`visiting`）保留给其他常量链；⑥ 证据里顺手记下 GAP-07 行「仍缺」里 `user_slice_addr`/重叠检测/32 位上限其实已由新批 R13/R37/R38 完成（22 行文本陈旧）——不改变本轮结论，供后续清理。

## 7. 备注
- 同轮只动 `crates/l-mir/src/lower.rs`（`resolve_const_alias` + 两个分支 + `FnRef` 臂 + 枚举载荷守卫 + `const_init_has_fn_ptr`）与 `crates/lanc/tests/const_strings.rs`（+1 测试、边界/头注释更新）；resolver/checker/MIR 形状/codegen/诊断码/内建名零改动；readall 无相关路径（性能不受影响，未重测）。
