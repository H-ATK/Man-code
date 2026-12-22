# GAP-03 P0：**按值 `self` 方法在 owned 值上的 move 语义**——`s.take()` 把接收者整体搬进被调函数（lowering 按地点路径标 moved；callee 的 owned `self` 参数函数末 drop 一次）——旧 `E-DOUBLE-DROP` → 现 `--check`/`--run` 通过；字段/数组元素/条件分支 flag/`into_s(self)`/`Copy` 结构体全过；负例（二次调用/`drop` 后/借用冲突/共享引用/未初始化）诊断保持；`method_receiver.rs` 2→4；测试 1741→1743；H3 仍过

> 台账：**B3** `docs/l9.5/mainline-40-rounds-2026-12-21-b3.md` R20；起点 HEAD `9ebafc0d`（B3-R19 收口）。
> 性质：**GAP-03（P0 借用/所有权/生命周期）**——B3-R13 修了方法接收者调整（`&mut T` 上调 `&self` 重借用 `&*r`、`r.byval()` 取 `*r`），并把「**按值 `self` 方法在 owned 值上的 move 语义未改（含 drop 字段的 `a.byval()` 仍旧 `E-DOUBLE-DROP`）**」明确登记为 GAP-03 泛型 move 余项（`method_receiver.rs` 模块文档）。本轮把这个边界补齐：
> - 现状探针（R13 后）：`let s = S(string_from("ab")); s.take()`（`fn take(self) i64`）→ **`E-DOUBLE-DROP`: `s` 被重复 drop/free**；`s.take()` 二次调用/`drop(s)` 后 → 已有 `E-USE-AFTER-MOVE`；`let r=&s; s.take()` → 已有 `E-BORROW-CONFLICT`；`r.take()`（`r:&mut S`）→ 已有 `E-MOVE-OUT-OF-REF`；`(&s).take()` → `E-MOVE-OUT-OF-REF`；`let s: S; s.take()` → 已有 `E-UNINIT-USE`；Copy 结构体 `c.get()` 两次正常。
> - **根因**：`crates/l-mir/src/lower.rs` 方法调用 Static 分支：按值 `self` 且接收者类型 == 目标 `self` 参数类型（`already = recv.ty == Some(recv_ty)`）时走 `lower_operand(recv)` → `Operand::Copy(base)`；**lowering 没把接收者标 moved**（直接调用 `take(s)` 有 `mark_user_call_args_moved`，方法调用接收者没有）。而 move_check 早已把 `Callee::Fn` 的 owned 实参（含 args[0]=接收者）当 move 标记/查 use-after-move，borrow 早已按「移动即写」（`check_move_or_read_operand`）查冲突 → 唯一缺的是 lowering 自己的 `moved` 集合（决定调用方作用域末是否再发 `Drop`）：调用方仍发 `drop(s)`，move_check 见「已 moved 再 drop」→ `E-DOUBLE-DROP`。被调函数的 `self` 是 owned 参数（MIR `_0: S`），函数末 `drop(_0)` 一次（`--emit-mir` 可见）。
> - **修复**（`lower.rs` 单文件，1 处 + 注释）：方法调用 Static 分支在 `let mut operands = vec![recv_operand];` 前：
>   ```rust
>   if already
>       && matches!(receiver, l_hir::HirReceiver::Value)
>       && self.types.data(recv_ty).needs_drop(self.types)
>   {
>       self.mark_operand_moved(&recv_operand);
>   }
>   ```
>   - 按**地点路径**标 moved（`mark_place_moved`）：owned 字段 `h.inner.take()` 只标 `h.inner`（之后 `h.k` 可读）；数组元素 `a[0].take()` 走 B2-R16 动态形状/通配 + 叶子 flag；条件分支（`if c { r = s.take() }`）走 B2-R4 根 flag 清除 → then 分支消费、else 分支作用域末 drop 一次；`drop(self)` 方法体照常。
>   - `needs_drop` 门槛：Copy 结构体 `c.get()` 不标 moved（纯数据拷贝、可重复调用；旧行为不变）。
>   - **不标** 引用接收者路径（`r.byval()`：`r: &mut S`/`&S` → `*r`）：owned 仍由 move_check 报 `E-MOVE-OUT-OF-REF`；在这里标 moved 会误清被借用根的 flag。
>   - 未改：move_check / borrow / check / resolve / codegen / 诊断码（**仍 102**）；`mark_user_call_args_moved`（直接调用）与 R13 的 `*r` 解引用分支不变。
> - **测试**（`crates/lanc/tests/method_receiver.rs` 2→**4**；测试 1741→**1743**；bins 129）：
>   - 新 `by_value_self_moves_owned_receiver`（正例；`--check` 0 + `--run` **真跑** exit 0 + `--emit-mir`）：① 直接 `s.take()`；② `drop(self)` 方法体 `s2.consume()`；③ owned 字段 `h.inner.take()` 后 `h.k` 可读；④ `into_s(self) -> String { return self.s }` 返回 owned 字段；⑤ 条件移动 `if c { return s.take() }` 走 `f(true)`/`f(false)` 两路；⑥ 数组元素 `a[0].take()` 后 `a[1].s` 可读；⑦ Copy 结构体 `c.get() + c.get()`；MIR 断言：`fn inherent_S_take(` 块内有 `drop(_0)`（callee 的 owned `self` 参数函数末 drop 一次）。
>   - 新 `by_value_self_move_rules`（负例，各 `--check` exit 1 + 码 + 文案）：① 第二次 `s.take()` → `E-USE-AFTER-MOVE`；② `drop(s)` 后 `s.take()` → `E-USE-AFTER-MOVE`；③ `let r=&s; s.take()` → `E-BORROW-CONFLICT`（「无法移动 `s`」）；④ `(&s).take()` → `E-MOVE-OUT-OF-REF`；⑤ 未初始化 `let s: S; s.take()` → `E-UNINIT-USE`。
>   - 既有 `method_calls_reborrow_mut_ref_receivers`（`r.get()`/`&mut b`/`&mut w.c`/`self.get()`/`r.byval()`（Copy）/`bump(&mut a)` 等）与 `method_receiver_boundaries`（`&T` 调 `&mut self`、`&mut`/`&` 上调 owned 按值 `self` → `E-MOVE-OUT-OF-REF`、嵌套 `&mut &mut`、`&mut C`→`&C` 不隐式强转）**全部仍过**（4/4）。
>   - 回归：crates 6 个 + lanc 29 定向（71 行/**1102** passed/0 failed/1 ignored）；`evidence-counts -Update` bins 129/tests 1747/ignored 6/cargo-passed 1741/门预期 1743=manifest ✓。
>   - 研究探针（未纳入测试，边界记录；`--check` 实测）：`Box<S>` 上调方法（`b.get()`/`b.take()`）→ `E-METHOD-NOT-FOUND`（`Box` 自动解引用方法调用整体未做）；`Vec<S>`（非 Copy 元素）下标 → `E-UNSUPPORTED`；混合名方法不自动判写（R13 边界，未动）。

## 1. 背景（R13 后的明确边界；`a.byval()` 含 drop 字段 → `E-DOUBLE-DROP`）

- B3-R13 修了方法接收者调整后，`method_receiver.rs` 模块文档写明：「按值 `self` 方法在 owned 值上的 move 语义未改（含 drop 字段的 `a.byval()` 仍旧 `E-DOUBLE-DROP`，属 GAP-03 泛型 move 余项；纯数据 `C` 正常）」。
- 探针（R19 末二进制，`--check`）：`struct S { s: String } impl S { fn take(self) i64 { return string_len(self.s) as i64 } } fn main() { let s = S(string_from("ab")); return s.take() }` → `E-DOUBLE-DROP: `s` 被重复 drop/free`。
- 相关能力（R13 已具备，未动）：`let r: &mut S = &mut s; r.take()` → `E-MOVE-OUT-OF-REF`；`let r = &s; s.take()` → `E-BORROW-CONFLICT`；`s.take()` 两次 → `E-USE-AFTER-MOVE`；`let s: S; s.take()` → `E-UNINIT-USE`；Copy 结构体 `c.get()` 正常。
- 为什么只有「调用方多 drop」这一处错：`crates/l-borrow/src/move_check.rs` 的 `Rvalue::Call` 对用户调用（`Callee::Fn`）的 owned 实参一律按 move 标 moved/查重复（方法调用的接收者是 `args[0]`，owned `S` → needs_drop）；`l-borrow/check.rs` 的 `Call` 实参按 `check_move_or_read_operand`（移动即写）查冲突——两者早已把接收者当搬走；只有 `lower.rs` 的调用方 drop 计划不知道。

## 2. 实现（`crates/l-mir/src/lower.rs` 单文件；+2 测试；模块文档更新）

1. `lower.rs` 方法调用 Static 分支（`let recv_operand = if already { ... } else { ... };` 之后、`let mut operands = vec![recv_operand];` 之前）：
   - `if already && matches!(receiver, l_hir::HirReceiver::Value) && self.types.data(recv_ty).needs_drop(self.types) { self.mark_operand_moved(&recv_operand); }` + 详细注释（为什么缺、为什么引用接收者不标、Copy 不标）。
   - 依赖既有机制：`mark_place_moved`（B2-R4 根 flag 清除 / B2-R9 字段 flag / B2-R16 动态下标通配）；`emit_remaining_drops` 按 `moved` 跳过调用方 Drop。
2. 测试：`method_receiver.rs` 模块文档更新（R20 起 owned 按值 `self` move 已支持；保留 Box/Vec 非 Copy/混合名边界说明）；新增 `by_value_self_moves_owned_receiver`、`by_value_self_move_rules`。
3. 未改：`move_check.rs`、`borrow/check.rs`、`check.rs`、`resolve.rs`、`emit.rs`、诊断码/文案。

## 3. 正确性 / 语义

- **所有权**：按值 `self` 方法调用的语义 = 把接收者 owned 值搬进被调函数。修复后：调用方 lowering 标 moved → 调用方不再 drop；callee 的 `self` 参数是 owned 局部（MIR `_0`）→ 函数末 `drop(_0)` 一次（`return`/`drop(self)`/消耗字段后残余字段均按既有 drop 规则）；总计 **drop 一次**。纯 Copy 类型照旧按值拷贝（不标 moved、不 drop）。
- **路径精度**：`mark_place_moved` 按 `move_key` 路径标记——`h.inner.take()` 只标 `h.inner`（`h.k` 仍可读；`h` 根 flag 的字段候选清 `inner` 的 flag）；`a[0].take()` 走动态下标形状（`emit_dyn_set` 清对应叶子 flag + 通配记录）；`if c { r = s.take() }` 清根 flag（then 分支消费；else 分支 flag 仍 true → 作用域末 drop 一次；`f(true)`/`f(false)` 真跑验证）。`uninit`/`drop` 后/二次调用/借用冲突仍由既有检查拒绝（不因标 moved 而放宽）。
- **引用接收者**：`r.byval()`（`r: &mut S`/`&S`）走 `recv_ref_inner` 分支 → `*r` copy；owned → move_check `E-MOVE-OUT-OF-REF`（R13 边界，未动）；不标 moved（避免误清借用根 flag）。
- **不引入新诊断**：诊断码仍 102；MIR 形状除调用方不再发 `drop` 外不变（callee `inherent_S_take` 仍 `drop(_0)`）。
- **测试**：`method_receiver` 4/4（含新 2）；回归 71 行/1102/0/1；H3 通过；全量门 + 完整 conformance。

## 4. 证据（修复前后探针对照；`--check`/`--run`）

| 探针 | R19 末（修复前） | **B3-R20（修复后）** |
|---|---|---|
| `let s = S(..); s.take()`（含 String） | `E-DOUBLE-DROP` | `--check` 0；`--run` exit 0 |
| `s.consume()`（方法体 `drop(self)`） | `E-DOUBLE-DROP` | 0 / exit 0 |
| `h.inner.take()` 后 `h.k` | `E-USE-AFTER-MOVE: h 已 move/drop` | 0 / exit 0 |
| `into_s(self) -> String { return self.s }` | `E-DOUBLE-DROP` | 0 / exit 0 |
| `if c { return s.take() }` 两路（`f(true/false)`） | `E-DOUBLE-DROP` | 0 / exit 0 |
| `a[0].take()`（`[S;2]`）后 `a[1].s` | `E-DOUBLE-DROP` | 0 / exit 0 |
| Copy 结构体 `c.get()` ×2 | 0 / exit 0 | 0 / exit 0（不变） |
| 二次 `s.take()` | `E-USE-AFTER-MOVE` + `E-DOUBLE-DROP` | `E-USE-AFTER-MOVE`（仅） |
| `drop(s); s.take()` | `E-USE-AFTER-MOVE` | `E-USE-AFTER-MOVE` |
| `let r=&s; s.take()` | `E-BORROW-CONFLICT` | `E-BORROW-CONFLICT` |
| `r.take()`（`r:&mut S`）/`(&s).take()` | `E-MOVE-OUT-OF-REF` | `E-MOVE-OUT-OF-REF`（不变） |
| `let s: S; s.take()` | `E-UNINIT-USE` | `E-UNINIT-USE` |

## 5. 测试 / 门 / 提交（回填）
- 测试数：1741 → **1743**；`method_receiver.rs` 2→4（`by_value_self_moves_owned_receiver`、`by_value_self_move_rules`）；诊断码 **102**；内建名 **32 行**；文法 69/95/17；bins 129。
- H3（B3-R20 后）：10k-fn 1.32s/151.1MB；10k-fields 0.26s/4.7MB；100k-lines 2.18s/260.1MB；200-deep 0.26s exit1；many-blocks-4k 0.53s/4.7MB；H3 STRESS PASSED。
- precheck（D91 P0 轮：1 次通过）——2026-12-22 09:16:32–09:23:41（≈428.7s；开跑 HEAD `9ebafc0d`（B3-R19 收口）+B3-R20；`CARGO_INCREMENTAL=0`）：musl 0、crates 0、lanc 定向 0（71 行/**1102** passed/0 failed/1 ignored：`method_receiver` **4**（2→4）、`l-mir/verify` **26**、`l-mir/lower` **19**、`l-frontend/lexer` **23**、`cli` **65**、`move_borrow` **3**、`init_flow` **11**、`checks` 384/1 ignored、`dap` 107 等；未含 conformance 15）、clippy 0、fmt 0、evidence-counts 0（`EVIDENCE COUNTS OK`）。
- **官方门尝试 1 通过（稳定树；2026-12-22 09:23:41–09:37:28，≈827.3s；开跑 HEAD `9ebafc0d`（B3-R19 收口；树含 B3-R20 未提交改动；D91 门中 → 窗内无提交 `9ebafc0d..HEAD` 空）**：**exit 0 / 1743 passed / 0 failed / 6 ignored / 146 行 / 827.3s / `QUALITY GATE PASSED` / 门后孤儿 0**；fmt 0、clippy 0、Linux musl 过；QEMU boot smoke + H1 fuzz；`method_receiver` **4**、`l-mir/verify` **26**、`l-mir/lower` **19**、`l-frontend/lexer` **23**、`cli` **65**、`move_borrow` **3**、`init_flow` **11**、`method_receiver` 4、`closure_owned_capture` 7、`const_strings` 18、`checks` 384/1 ignored、`box_heap` 7、`box_field_move` 6、`borrow_soundness` 44、`replace_swap` 4、`for_borrow` 4、`array_elem_flags` 14、`array_init` 2、`tuple_syntax` 6、`tuple_struct` 2、`real_bench` 5、`miscompile_probes` 8、`conformance` 15（完整）、`grammar_contract` 5、`nll` 2、`dap` 107 等；`evidence counts` 门内 `EVIDENCE COUNTS OK`。**P-51**：窗内无提交（`9ebafc0d..HEAD` 空）→ 无需 P-51 重跑（门即稳定树）；**最终 1743 = 门 1743 + 0**（R19 1741 + `method_receiver` 2→4）。**D91 实测**：precheck 1 次通过 + 门 1 次；无失败/flake；门 827.3s（~13.8min；本机当时负载较高）。
- **P-51**：窗内无提交（`9ebafc0d..HEAD` 空）→ 无需 P-51 重跑（门即稳定树）；见上。
- 最终：**1743 = 门 1743 + 0**；**提交**：**`140506b9`**（`crates/l-mir/src/lower.rs` 方法调用 Static 分支：owned 按值 `self` 接收者标 moved、`crates/lanc/tests/method_receiver.rs` 2→4、B3-R20 证据、P-129、21 §362、22 GAP-03、`evidence-counts.json`（tests 1747）、B3 台账 + 状态提交）；**门后孤儿 0**；**用户要求：本轮结束后暂停，不自动开 B3-R21（B3 进度 20/40；恢复时由用户指示）**。

## 6. 边界（如实）与后续
- **本轮范围**：`crates/l-mir/src/lower.rs`（方法调用 Static 分支：owned 按值 `self` 接收者标 moved）；`crates/lanc/tests/method_receiver.rs`（模块文档 + 2 测试）；其余零改动。
- **未做/边界**：`Box<S>` 方法调用整体未做（`E-METHOD-NOT-FOUND`，含 `b.get()`/`b.take()`——GAP-03 余项）；`Vec<S>` 非 Copy 元素下标 `E-UNSUPPORTED`；`&T` 调 `&mut self`、嵌套 `&mut &mut` 自动解引用、`&mut`→`&` 隐式强转、`&mut` 接收者实参自动降级、混合名方法自动判写（R13 边界，未动）；`r.byval()` 引用上按值 owned 仍 `E-MOVE-OUT-OF-REF`（正确拒绝，不搬迁）；非 Copy 元素 `Vec` 的 move 语义（`vec_remove`/`vec_pop` owned 等）另项；`FnOnce`/`&mut` match/`if let` 绑定（GAP-03 余项）未动；线程/锁/SMP/litmus、泛型 move/`Vec` 元素级 move、Drop trait、`Shared` 引用 T 未动。
- 仍缺（D90 全部 1.0 必做）：GAP-03 余项（**FnOnce**、方法 auto-mutation 余项（混名/按值 self/`&mut T` 引用语义）、`*r` 引用 T/更广自别名、自定义迭代器、`&mut` match/`if let` 绑定、线程/锁/SMP/litmus、泛型 move/`Vec` 元素级 move、Drop trait、条件分支流敏感、`Shared` 引用 T）；GAP-07 余项（映射/权限/页表校验、`cap_revoke_all(domain)`、`validate`/EFAULT、故障处理、TOCTOU、页表隔离/CR3、CoW/在途 DMA、MMIO 解映射、跨包域检查、syscall 边界等；注：`user_slice_addr`/重叠检测/32 位上限已由新批 R13/R37/R38 实现，22 行「仍缺」文本陈旧待清理）；GAP-25 余项（readall 继续：parse(lex 0.12 + parser 0.10)、lower 段 0.234、resolve 0.217、verify1 0.163、moves 0.155、check 0.082；夜间 `-Hours 8`、Linux 宿主全量、多机/RSS、parser 形式等价、`entry_alloca` 全槽类）；GL-11c 余项（HashMap 其他键值/`Entry`/`for`/`try_with_capacity`、`Box<HashMap>` for/Entry、`vec_try_with_capacity`、std/async/TLS/threads、allocator/Region/PlatformSpec）；GAP-28 余项（位域/寄存器布局 OQ-U-05、const 泛型 OQ-U-06、`const fn` 长度位置、枚举内指针/函数指针载荷、闭包/条件函数指针初值、`const fn` 内 const 指针/函数指针调用、`const` 聚合里的指针）；GL-04f/GAP-19 余项（`if let`/`while let`/`let ... else` 等）；GL-11a/b/d/f–k、GL-08/09/10、手册/dogfood/契约、COMMON-01。
- **GAP-03 仍 🟡**（B3-R2/R3/R7/R8/R13/R20 六刀：ref 重借用/`r.byval()`/闭包自动判写/按值 self move 等；FnOnce/泛型 move/并发借用/Drop trait 仍在）；GAP-25、GL-11c/GAP-30、GAP-07、GAP-28、GAP-19/GL-04f 仍 🟡；Gate-L 未过、无发布；诊断码 **102**；测试 **1743**；bins **129**；文法 69/95/17。
- **落点/经验**：① **lowering 的 `moved` 集与 move_check/borrow 是两套账**：move_check 早把「方法接收者 owned」当 move、borrow 也按移动即写查——唯一缺的是 `lower.rs` 调用方 drop 计划（`mark_place_moved`）；所以「已报 E-DOUBLE-DROP 但 borrow/use-after-move 都对」的形态，优先查 lowering 是否漏标 moved（对照 `mark_user_call_args_moved`）；② **按地点路径标**（复用 `mark_place_moved`）自动带字段/数组元素/条件 flag 语义——不要整根标；③ **排除引用接收者**（`r.byval()` 走 `*r`）与 **Copy 类型**（`needs_drop` 门槛）；④ 新测试用 `--run` 真跑（双 free 会崩）+ MIR `drop(_0)` 断言 + 负例五连；⑤ method MIR 符号名是 `fn inherent_S_take(`（不是 `fn take(`）；⑥ 下轮候选：GAP-03 的 `Box<S>` 方法调用/`*r` 引用 T/`FnOnce`，或 GAP-25 parse/lower，或 GL-11c `vec_try_with_capacity`。

## 7. 备注
- 同轮只动 `crates/l-mir/src/lower.rs`（8 行判断 + 注释）、`crates/lanc/tests/method_receiver.rs`（文档 + 2 测试）；其余 lowering/borrow/check/codegen/诊断零改动；未改 R13/R14–R19 的优化。
