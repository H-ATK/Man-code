# GL-11a 主线 R13（2026-12-19）：`&dyn Trait` 字段/payload + `Vec<&dyn Trait>` 元素方法调用（修复 277 交主线缺口①、②）+ GL-11a 收口审计

> 用户 2026-12-19：“继续。每轮结束后自动下一轮。直接开40轮” → **主线 R13/40**。台账：`docs/l9.5/mainline-40-rounds-2026-12-19.md`。
> 修复 AI 277（`docs/l6/repair-277-enum-payload-and-dyn-boundaries-2026-12-19.md` §2）发现两个编译器核心缺口并“交主线”（修复 AI 不碰 l-hir/l-mir/l-borrow）：
> ① `&dyn Trait` 出现在**结构体字段/枚举 payload**（含 `Option<&dyn Op>` payload）→ `E-TYPE-UNKNOWN：找不到 trait Op`（形参/局部/`Option<&dyn Op>` 局部正常）；
> ② `Vec<&dyn Trait>` 的 `v[0].run(1)` 误报 `E-DOUBLE-DROP`（`let r = v[0]; r.run(1)` 正常）。
> R13 修 ①、② + 做 GL-11a 收口审计（GAP-28 剩余项与 OQ-U-05/06 待设计登记；③ `&dyn Fn` 字段/索引调用语法边界保持不改，见 §4）。

## 1. 缺口①：`&dyn Trait` 字段/枚举 payload 解析（`crates/l-hir/src/resolve.rs`）

- **根因**：`run()` 里 `resolve_traits(&program.items)` 原先在**填字段/枚举 payload 之后**（第二遍前）才调用；`lower_type` 的 `Dyn` 分支要靠 `trait_ids` 查 trait → 填字段时 trait 还没登记 → `E-TYPE-UNKNOWN：找不到 trait`。形参/局部在函数体解析阶段才 lower，所以正常。
- **修复**：把 `resolve_traits` 前移到 **predeclare（struct/enum 占名）之后、第 0.5 遍填字段/枚举 payload 之前**。`resolve_traits` 只依赖 struct/enum 类型名（已 predeclare）+ `const_asts`（R3 已提前收集）+ trait 自身声明，不依赖函数/常量登记，因此前移安全；`resolve_traits` 内部仍按声明顺序登记 trait（trait 签名里的前向/自引用 `&dyn` 仍以既有行为为准）。
- **效果**：`struct Holder { op: &dyn Op }`、`enum E { A(&dyn Op), B }`、`enum EO { O(Option<&dyn Op>), N }`、`struct NamedHolder { n: &dyn Named }` 全部可编译/运行；**trait 声明可后置**（`Holder` 写在 `trait Op` 之前也可用，因 trait 表在填字段前已就绪）；`h.op.run(1)` 经字段的 trait object 方法调用、`match E::A(op) => op.run(2)`、`Option<&dyn Op>` payload 的 `match` 解包均正常（测试 `crates/lanc/tests/dyn_storage.rs::dyn_trait_fields_payloads_and_forward_trait_decl_run`，`--check`/`--run` 0）。
- **不变**：`&dyn Fn` 字段/payload 原本就走内建签名（不查 trait 表），行为不变；trait 对象布局（`{data,vtable}` 16B）/layout_of 不变；无新诊断码/关键字/EBNF。

## 2. 缺口②：`Vec<&dyn Trait>` 元素方法调用误报 `E-DOUBLE-DROP`（`crates/l-borrow/src/move_check.rs`）

- **根因**（MIR 证据）：`v[0].run(1)` 的动态分派 lowering 把接收者胖指针的 data 指针作为 **`Callee::Dyn` 的第 0 个实参**：`_9 = call vtable[0](copy _4.ptr.*[_6 x 16].vtable)(copy _4.ptr.*[_6 x 16].data, const 1i64)`；`move_check` 把 `Callee::Dyn` 当“用户函数按值传参”，对实参 `operand_root` 检查 `needs_drop` → 根 `_4`（`Vec<&dyn Op>`，needs_drop=true）被标成 **moved**；函数末 `drop(_4)` 又看到 dropped → 误报 `E-DOUBLE-DROP：v 被重复 drop/free`。`let r = v[0]` 走 `Copy` 元素（`&dyn Op` 是 Copy）不搬根，所以正常；`vec_len(v)` 不触发。
- **修复**：`move_check` 的 `Rvalue::Call`：`Callee::Dyn` 不再整体进 `user_call`；对其**第 0 个实参**（接收者 data 指针）只做 `check_operand`（借用/读，不标 moved）；`Callee::Fn`/`Indirect`/`Closure` 与 `Dyn` 的**其余实参**仍按 owned move 处理（方法自己的按值参数搬移语义不变）。真正显式 `drop(s); drop(s)` 仍报 `E-DOUBLE-DROP`（测试 `real_double_drop_is_still_rejected`）。
- **效果**：`let mut v: Vec<&dyn Op> = vec_new(); vec_push(v, d); vec_push(v, &c as &dyn Op); v[0].run(1) + v[1].run(10)` 正常；`let r = v[0]; r.run(2)` 仍正常；`vec_len(v)` 仍正常（测试 `vec_dyn_trait_element_method_calls_run`，`--check`/`--run` 0）。
- **边界**：若 `&dyn` 方法有自己的 owned 按值参数（如 `fn take(&self, s: String)`），额外实参仍按 move 处理；`Callee::Dyn` 的 arg0 恒为 data 指针（D67 对象安全只允许 `&self`/`&mut self` 方法，按值 self 不可用）。

## 3. 验证

- 定向（2026-12-19 13:3x）：新 `crates/lanc/tests/dyn_storage.rs` **3/3**（字段/payload/前向 trait；`Vec<&dyn Trait>` 元素方法调用；显式 double drop 仍拒）；`cargo test -p l-borrow` **6/6**（借用/移动既有回归）。
- precheck（2026-12-19 13:28–13:31，196.8s）：`l-frontend` **66 passed**（含 `grammar_contract` 4/4、`contract` 6/6）；`l-hir` + `l-borrow` 回归全过（含 `l-borrow` 6/6）；`checks` 363 passed + 1 ignored + 13 个 const/layout/dyn 系（`const_fn` 4、`dyn_storage` **3**、`layout_generic_len` 3、`layout_in_len` 3、`layout_builtins` 3、`const_assert` 3、`const_enum` 3、`const_static` 6、`const_nested_read` 3、`const_len_expr` 3、`const_array_len` 3、`const_eval_ops` 3、`const_eval_float_cast` 3）= **404 passed / 0 failed / 1 ignored**；`clippy -p l-frontend -p l-hir -p l-mir -p l-borrow -p lanc --all-targets -- -D warnings` → **0**；合计 **613 passed / 1 ignored**（39 result 行，含各 crate 单测/集成测试）。
- **官方本地全量门**（2026-12-19 13:32–13:41；main `8248aca`（Lead 编辑器文档）+ R13 改动；默认 target、串行、无并发全量门）：**exit 0 / 1409 passed / 0 failed / 6 ignored / 107 result 行 / 533.9s / `QUALITY GATE PASSED`**；fmt 0、clippy 0、Linux musl check 过；QEMU boot smoke 1 + H1 fuzz 1；**门后孤儿 0**（无 `a.out`/`lanc`/`qemu` 残留；temp `a.out` 0）。
  - **并发/窗口如实记录**：门启动时 main 为 `8248aca`（Lead 编辑器文档，仅文档）；门运行中 Lead 提交 `f6eaf1d`（编辑器文档）与修复 AI 提交 `280` `7f62954`（`docs/l7/acceptance-18.8.md` + `repair-280-*.md` + 待修清单；**仅文档/验收，无代码/测试**）；R13 提交 `741970f` 在其上 → **代码/测试树与门树一致**；**1409 = 1406（R12 门）+ `dyn_storage` 3**；`dap 49`、`bin 62` 不变。
- **CI**：R10 `50444866797` success；R11 `50446948545` success；R12 `50448743495` **success**；276 `50444146625` success；277 `50445599110` success；278 `50447105407` success；279 `50448592567`/`50448348753` **success**；280 `50450107999`（in_progress；R14 核对）；R13 推送后触发（HEAD 为本轮状态提交；写稿时 pending；R14 核对回填）。
- **孤儿清理/提交**：**门后孤儿 0**（清理前后候选：仅 DSH 自身进程；未杀任何测试进程；temp `a.out` 0）；提交 **`741970f`**（feature/docs：`resolve.rs` + `move_check.rs` + 新 `dyn_storage.rs` + P-29 + 06/17/22/三环镜像 + 手册 §8.2；9 文件 +267/−15；在 280 `7f62954` 之上）；状态提交（本证据/台账/21/交接/HANDOFF/manifest + 待修清单 277 标注 + hash 回填）见 `git log`。

## 4. GL-11a 收口审计（R13 后）与 277 缺口③

**277 缺口处置**
- ① `&dyn Trait` 字段/枚举 payload → ✅ R13 修复（§1）；测试覆盖字段/枚举 payload/`Option<&dyn Op>` payload/前向 trait 声明/多个 trait。
- ② `Vec<&dyn Trait>` 元素方法调用 `E-DOUBLE-DROP` → ✅ R13 修复（§2）；真 double drop 回归保留。
- ③ `&dyn Fn` 字段/Vec 元素**调用语法** `hh.cb(2)`/`vh[0](2)` → **保持不改（明确边界）**：当前调用语法只支持函数名/局部闭包/`&dyn Fn` 变量名（`let cb = hh.cb; cb(2)`、`let cb = vh[0]; cb(2)` 可用；`&fn_ptr as &dyn Fn` 按设计 `E-UNSUPPORTED`，用闭包）；这是调用表达式 callee 的语法边界（非类型系统缺陷），后续如做“任意可调用表达式”再动 05/parser/resolve；记入待修提示/证据，**不作为 R13 修复项**。
- 说明：修复 AI 在待修清单里把 ①② 标为“交主线”；R13 已实现并回归，待修清单条目由主线在收口时标注/修复 AI 下一轮核对删除（见 §5）。

**GAP-28 审计（R13 后，摘要；明细见 R10 §2、R11 §1、R12 §1）**
- ✅ 已落地：`const` 读取（标量/数组/结构体/枚举嵌套，R1–R6）；常量运算/比较/逻辑/浮点/`as`（R1–R2）；`static`/`const` 聚合/枚举初始化（R5–R6）；数组长度/重复次数常量表达式（R3/R4/R9/R10）；编译期断言 `const _: () = assert(cond)`（R7；`E-ASSERT-FAILED`）；布局内建 `size_of`/`align_of`/`offset_of`（R8/R9/R10，含内建泛型/枚举载荷/重复/前向/寄存器布局）；`const fn`（R11/R12：`let`/赋值/`if`/`while`/`for 整数范围`/`loop`/`break`/`continue`/`assert` + 嵌套调用 + 读 const；调用 fuel=1024、循环 fuel=4096、嵌套≤32；运行期普通函数）。
- ⬜ 仍未做：**位域**（设计缺口 → 19 §4.10 **OQ-U-05**，无语法/布局/读写细则）、**const 泛型**（设计/前置缺口 → **OQ-U-06**，依赖用户泛型 GL-04b）、`const fn` 的**长度位置**（resolve 未接函数调用）/`for-each`/递归/`unsafe`、字符串/非零指针静态初值、长度位置的比较/逻辑/浮点常量求值、`const fn` 进入数组长度/重复次数、位布局/寄存器位域。
- **GAP-28 仍 🟡 未关闭；Gate-L 未过、无发布。** 下一轮起主线按台账进入 P0（R14–R17 GAP-03）；GL-11a 剩余（位域/const 泛型/const fn 长度等）继续留 evidence/OQ，设计定案后再排轮次。

## 5. 下一步（R14 主线继续）

- **R14**：P0 **GAP-03** 第一刀（按 `docs/l9.5/mainline-40-rounds-2026-12-19.md` 台账 R14–R17：线程/SpinLock/Mutex/Once/SMP/litmus；先核对 23 章/17 章/22 章当前状态与既有测试）；GL-11a 未收口项（位域 OQ-U-05、const 泛型 OQ-U-06、`const fn` 长度位置）按 OQ/设计稿推进，不猜语法。
- 边界：Gate-L 未过、无发布；GAP-28 🟡；P0 GAP-03/07/25；诊断码 100。
- 证据/台账：本文件、`docs/l9.5/mainline-40-rounds-2026-12-19.md`、21 §263；`HANDOFF.md`、`status/manifest.json`、`KNOWN_PITFALLS.md` P-29。
