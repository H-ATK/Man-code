# GAP-28/GL-11a：`static` 前向引用——初值可引用源码里更晚出现的 static（取地址/重定位）；`static mut P: *mut i64 = X`（X 在后）、`= &mut (*Y)`、`[*mut i64; 2] = [X, Y]`、`&mut (*SX).b`（SX 在后）端到端可用；`const_strings.rs` 15→17；测试 1714→1716；H3 仍过

> 台账：**B3** `docs/l9.5/mainline-40-rounds-2026-12-21-b3.md` R3；起点 HEAD `5364b1f9`（B3-R2 收口）。
> 性质：**GAP-28（P1 编译期/静态/位域/const 泛型）**——B2-R26/R27/R29 静态指针/函数指针/聚合初值落地后的边界「`static` 前向引用不支持」（GAP-28 余项）；实测 B3 起点：`static mut P: *mut i64 = B; static mut B: i64 = 7i64` → `E-RESOLVE-UNDEFINED`（找不到名字 `B`）；`&mut (*B)` / `&(*B)` / `[*mut i64; 2] = [X, Y]` / `&mut (*SX).b`（目标在后）同样报错。原因：resolve 的 static 循环「解析初值 → 才把该 static 插进 `self.statics`」，单遍按源码顺序 → 看不到后面的 static；而 `const` 在 static 之前已预登记（所以 const 链/前向早已可用）。本轮把 static 解析改为**两遍**：先登记所有 static 名字/类型/可变性（并做完属性/类型/CS/Cap/对齐/Sync 检查），再按源码顺序解析初值并 push `HirStatic`（push 顺序 = 登记 index）。**P1/静态轮 → D91 全量门 + 完整 conformance**（沿用 P0 流程）。
> 诊断码仍 **102**（零新码）；内建名仍 **32 行**；**测试 1714 → 1716（+2：`const_strings.rs` 15→17）**；bins 仍 128；文法仍 69/95/17。

## 1. 背景（GAP-28 余项：`static` 前向引用）

- 现状实测（B3 起点 `5364b1f9`，`--check`）：
  - `static mut P: *mut i64 = B` + 后面的 `static mut B: i64 = 7i64` → `E-RESOLVE-UNDEFINED`（找不到名字 `B`）；
  - `static mut P: *mut i64 = &mut (*B)` / `static mut PC: *const i64 = &(*B)`（B 在后）→ 同；
  - 反向（目标在前）正常：`static mut B` 先、`P` 后 → 0；`const` 链前向 `const K` 在前/`const J = K` 正常（consts 在 L533 已预登记）。
- 原因（`crates/l-hir/src/resolve.rs`）：static 循环在解析每个初值（`resolve_expr(init)`）**之后**才 `self.statics.insert(name, (index, t, mutable))`；单遍按源码顺序 → 初值解析时后面的 static 还不在 `self.statics`。`in_static_init` 已放行取 `static mut` 地址（R29），`eval_static_init`/IR 全局发射也本就按 `hir.statics` 顺序（LLVM 允许前向引用）——缺的只是 resolve 的登记时机。
- 本轮：static 两遍解析（先登记、后解析初值）。`static` 前向引用属于「取地址/重定位」能力（读 static 值仍不支持），与 R29 规则一致：前向目标为 `static mut` 时可 `&mut (*B)`/`&(*B)`/`B`/`&mut (*B)[i]`/`&mut (*SX).b`；前向目标为不可变 static 时 `&mut (*B)` → `E-ASSIGN-IMMUTABLE`；不可变 raw-ptr static 仍 `E-STATIC-NOT-SYNC`（前向指针静态须 `static mut`）。

## 2. 实现（B3-R3，`crates/l-hir/src/resolve.rs`）

- 新增 `PendingStatic<'a> { name, ty, mutable, used, align, section, init, span }`（模块级，同 `CaptureDraft`）。
- static 循环拆两遍：
  - **第一遍**（attrs 校验、`#[repr(align)]`、`lower_type`、CriticalSection/Cap 禁令、align ≥ 自然对齐、`Sync` 检查）：照旧；末尾改为 `let index = self.statics.len() as u32; self.statics.insert(name.clone(), (index, t, *mutable)); pending_statics.push(PendingStatic { … })`——**不再在本遍解析初值**。
  - **第二遍**（循环后）：按 pending 顺序 `self.in_static_init = true; let e = self.resolve_expr(p.init); self.in_static_init = false;` 并 `self.hir.statics.push(HirStatic { name, ty, init: e, mutable, used, align, section })`——push 顺序 = 第一遍登记顺序 → `index` 与 `hir.statics` 下标一致。
- 未改：`check.rs`（static 初值 checker 规则、`&mut` 不可变 static 拒绝、Sync、类型吸收）、`lower.rs::eval_static_init`、MIR/verify/emit/codegen（全局按 `hir.statics` 顺序发射；前向 `@X` 由 LLVM 解析）、诊断码/内建名/语义。
- 诊断顺序变化（如实）：所有 static 的**类型/属性/Sync/对齐**诊断现在先于**初值解析**诊断输出（原先按 static 逐项交替）；诊断码、条数、归属不变；回归验证无测试依赖该顺序。

## 3. 行为（探针 + 测试；`--run` exit 0）

| 形态（B3-R3 后） | 结果 |
|---|---|
| `static mut P_X: *mut i64 = X`，`X` 在 P_X 之后 | 0；`**P_X`=5；IR `@P_X = internal global ptr @X`（在 `@X` 之前） |
| `static mut P_R: *mut i64 = &mut (*Y)`，Y 在后 | 0；`**P_R`=11；`**P_R = 13` 后 `*Y`=13；IR `ptr @Y` |
| `static mut PA: [*mut i64; 2] = [X, Y]`，X/Y 在后 | 0；`*((*PA)[1])`=13；IR `[2 x ptr] [ptr @X, ptr @Y]` |
| `static mut P_F: *mut i64 = &mut (*SX).b`，SX 在后 | 0；`**P_F`=4；`**P_F = 44` 后 `(*SX).b`=44；IR `getelementptr inbounds (i8, ptr @SX, i64 8)` |
| 反向（目标在前）/ `const` 链前向 | 保持 0（`back_ref`/`fwd_const` 仍过） |
| 负例：`static mut P: *mut i64 = B`，`static mut B: u8 = 1u8` | `E-TYPE-MISMATCH`「static 初值需要 `*mut i64`」 |
| 负例：`static mut P: *mut i64 = &mut (*B)`，`static B: i64 = 7i64`（不可变） | `E-ASSIGN-IMMUTABLE`「不可变 `static` 不能取 `&mut`」 |
| 负例：`static mut P: *mut i64 = QQ` | `E-RESOLVE-UNDEFINED`「找不到名字 `QQ`」 |
| 负例：`static mut Q: i64 = *B`（前向读值） | `E-UNSUPPORTED`「`static Q` 的初值必须是常量」 |
| 负例：`static PC: *const i64 = &(*B)`（不可变 raw-ptr，前向） | `E-STATIC-NOT-SYNC`（raw ptr 非 Sync；前向指针静态须 `static mut`） |

## 4. 测试（`crates/lanc/tests/const_strings.rs` 15→17；测试 1714→1716；bins 128）

- 新 **`static_forward_references`**：正例 `--check`/`--run` 0 + `--emit-ir` 断言（`@P_X = internal global ptr @X`、`@P_R = internal global ptr @Y`、`@PA = internal global [2 x ptr] [ptr @X, ptr @Y]`、`@P_F = ... getelementptr inbounds (i8, ptr @SX, i64 8)`；并断言 `@P_X` 全局在 `@X` 全局**之前**发射——LLVM 前向引用）。
- 新 **`static_forward_reference_boundaries`**：5 负例（前向类型不符 `E-TYPE-MISMATCH`；前向 `&mut` 不可变目标 `E-ASSIGN-IMMUTABLE`；未定义 `E-RESOLVE-UNDEFINED`；前向读值 `E-UNSUPPORTED`；不可变 raw-ptr 前向 `E-STATIC-NOT-SYNC`）。
- 既有 `const_strings` 15 测试（B2-R22/R26/R27/R28/R29 的 const/static 字符串、`*mut` 非零初值、const 指针、函数指针等）全过；回归：crates 6 个全过；`const_strings` 17、`borrow_soundness` 44、`replace_swap` 4、`for_borrow` 4、`move_borrow` 2、`array_elem_flags` 14、`array_init` 2、`checks` 383/1 ignored、`box_field_move` 6、`box_heap` 5、`init_flow` 10、`field_moves` 3、`nll` 2、`enum_drop` 3、`partial_init` 2、`tuple_syntax` 6、`tuple_struct` 2、`real_bench` 5、`closure_owned_capture` 3、`ref_container_borrow` 2、`hashmap` 5、`target32_*`、`cli` 64、`fmt` 7、`test_cmd` 26、`dap` 107 等（70 行/1075 passed/0 failed/1 ignored → 见 §5 回填）。
- `evidence-counts -Update`：bins 128、tests **1720**、ignored 6、cargo-passed **1714**、门预期 **1716** = manifest ✓。

## 5. 测试 / 门 / 提交（回填）
- 测试数：1714 → **1716**；`const_strings.rs` 15→17；诊断码 **102**；内建名 **32 行**；文法 69/95/17；bins 128。
- H3（B3-R3 后；`scripts\stress-h3.ps1 -Scale 1.0`）：10k-fn 2.13s/184.3MB；10k-fields 0.25s/4.7MB；100k-lines 2.40s/251.5MB（预算 10s/2048MB）；200-deep 0.24s exit1；many-blocks-4k 0.70s/66.8MB；H3 STRESS PASSED（硬预算）；readall 40k 约 10.7s（R3 非 perf 轮；R2 后水平）。
- precheck 尝试 1 通过（2026-12-21 23:38:33–23:44:29，≈356.3s；开跑 HEAD `5364b1f9`（B3-R2 收口；修复 AI 窗口 423–462 已收尾、待命；D91 门中只读/待命）+B3-R3；`CARGO_INCREMENTAL=0`）：musl 0、crates 0、lanc 定向 0（70 行/**1075** passed/0 failed/1 ignored：const_strings **17**、borrow_soundness 44、replace_swap 4、for_borrow 4、move_borrow 2、array_elem_flags 14、checks 383/1 ignored、box_field_move 6、init_flow 10、tuple_syntax 6、dap 107 等；未含 conformance 15）、clippy 0、fmt 0、evidence-counts 0；无重试/无失败。
- **官方门尝试 1 通过（稳定树；2026-12-21 23:44:30–23:56:32，≈722.1s；开跑 HEAD `5364b1f9`（B3-R2 收口；树含 B3-R3 未提交改动；D91 门中修复 AI 只读/待命 → 窗内无提交 `5364b1f9..HEAD` 空）**：**exit 0 / 1716 passed / 0 failed / 6 ignored / 145 行 / 722.1s / `QUALITY GATE PASSED` / 门后孤儿 0**；fmt 0、clippy 0、Linux musl 过；QEMU boot smoke + H1 fuzz；`const_strings` **17**、`borrow_soundness` 44、`replace_swap` 4、`for_borrow` 4、`move_borrow` 2、`array_elem_flags` 14、`array_init` 2、`checks` 383/1 ignored、`box_field_move` 6、`box_heap` 5、`init_flow` 10、`tuple_syntax` 6、`tuple_struct` 2、`real_bench` 5、`conformance` 15（完整）、`grammar_contract` 5、`nll` 2、`cli` 64、`dap` 107 等；`evidence counts` 门内 `EVIDENCE COUNTS OK`。**P-51**：窗内无提交（`5364b1f9..HEAD` 空）→ 无需 P-51 重跑（门即稳定树）；**最终 1716 = 门 1716 + 0**（R2 1714 + `const_strings` +2）。**D91 实测**：precheck 1 次 + 门 1 次；无测试失败/flake；门 722.1s（~12min）。
- **P-51**：窗内无提交（`5364b1f9..HEAD` 空）→ 无需 P-51 重跑（门即稳定树）；见上。
- 最终：**1716 = 门 1716 + 0**；**提交**：**`77fd8f9b`**（`crates/l-hir/src/resolve.rs` `PendingStatic`+两遍 static 注册 + `crates/lanc/tests/const_strings.rs` 15→17 + `evidence-counts.json`、B3-R3 证据、P-112、21 §345、22 GAP-28、三环 GL-11a、17 编译期/静态行、B3 台账 + 状态提交）；**门后孤儿 0**；**下一轮 B3-R4 自动开始**。

## 6. 边界（如实）与后续
- **边界**：只支持「取地址/重定位」形态的前向引用（`X`、`&mut (*X)`、`&(*X)`、`&mut (*X)[i]`、`&mut (*SX).b`、聚合内元素）；**读取前向 static 的值**仍 `E-UNSUPPORTED`（`*B` 作初值）；**不可变 static** 需 `Sync` → raw-ptr 类型（`*const T`/`*mut T`）不可变 static 仍 `E-STATIC-NOT-SYNC`（前向指针静态须 `static mut`）；`static` 初值里 `&mut` 仍只能指向 `static mut`；`const` 聚合里的指针（`const PS: [*const T; 2]`）不支持（B2-R27 边界，未变）；前向引用**循环**（`A` 初值引用 `B`、`B` 初值引用 `A`）未单测（地址重定位应可；本轮只测单向）；`static` 初值里函数名前向引用（`static F: fn(..) = inc`，`inc` 在后）未单测（函数签名在前置遍已登记；静态读 `F` 是 `*const fn` 需解引用——B2-R26 语义未变）；`#[link_section]`/`#[repr(align)]`/`#[used]` 与两遍解析组合未单测（pending 原样携带）；诊断**顺序**变化已记录；未做形式化。
- 仍缺（D90 全部 1.0 必做）：**GAP-28 余项**：位域/寄存器布局（OQ-U-05）、const 泛型（OQ-U-06）、`const fn` 长度位置、`static` 前向引用（本轮已做，余：前向读值/循环/函数名前向单测）、枚举内指针、闭包/条件函数指针初值、const 指针/函数指针聚合、`const fn` 内 const 指针、两层以上别名；**GAP-03 余项**（FnMut/FnOnce、更广自别名、自定义迭代器、`&mut` match/`if let` 绑定、OQ-U-07/08/09/线程锁 SMP）；**GAP-25 余项**（readall 40k 10.4–10.9s 继续、夜间 `-Hours 8`、Linux 宿主全量、多机/RSS、parser 形式等价、`entry_alloca` 全槽类）；**GAP-07 余项**（`validate`/EFAULT、页表/CR3、32 位 hosted/内核堆、`user_copy_*` 32 位 in-range、`cap_revoke_all(domain)`、TOCTOU/DMA）；GL-11c 余项（HashMap 其他键值/`Entry`/`for`/`try_with_capacity`、`Box<Vec<T>>` 多级方法、`Box<HashMap>`、std/async/TLS/threads、allocator/Region/PlatformSpec）；GL-04f/GAP-19 余项；GL-11a/b/d/f–k、GL-08/09/10、手册/dogfood/契约、COMMON-01。
- **GAP-28 仍 🟡**（本轮补 `static` 前向引用；位域/const 泛型/`const fn` 等仍在）；GAP-03、GAP-25、GL-11c/GAP-30、GAP-07、GAP-19/GL-04f 仍 🟡；Gate-L 未过、无发布；诊断码 **102**；测试 **1716**；文法 69/95/17；bins 128。
- **落点/经验**：① static 前向引用的阻塞点不在 checker/lower/codegen（R29 的 `eval_static_init`/IR 全局发射/`in_static_init` 早就支持重定位），而在 resolve **登记晚于初值解析**——把「登记（名字/类型/index）」与「解析初值」拆两遍即可；② `const` 早已预登记（const→前向可用），static 缺的正是同等待遇；③ `index` 用「登记顺序」而非 `hir.statics.len()`（第二遍才 push）——保证与 `hir.statics` 下标/IR 全局顺序一致；④ 前向指针静态仍受 `Sync` 规则约束（raw ptr 非 Sync）→ 实际上有用的是 `static mut` 重定位；⑤ 诊断顺序会从「逐 static 交替」变成「类型/属性全在前、初值在后」——改 resolve 两遍时要预期并回归依赖顺序的测试；⑥ 写测试时用 `--emit-ir` 断言「前向指针全局在目标全局之前发射」把 LLVM 允许前向引用这件事钉住。
