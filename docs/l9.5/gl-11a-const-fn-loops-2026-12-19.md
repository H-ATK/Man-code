# GL-11a 主线 R12（2026-12-19）：`const fn` 循环/赋值扩展 + 循环 fuel

> **R20 后续更新（2026-12-19）**：`const fn` 的数组 for-each 与局部/`const` 数组下标**读**自 R20 起支持；下标/字段**赋值**仍拒；见 `gl-11a-const-fn-arrays-2026-12-19.md`、21 §270。
>
> **R19 后续更新（2026-12-19）**：`const fn` 递归自 R19 起**允许但有界**（深度 ≤32 层 + 调用预算 1024 次；`fact`/`fib`/互递归可编译期求值；死递归/超深 →「嵌套过深」；`for-each`/字段·下标赋值仍拒）；本文「递归显式拒绝」以 R19 证据（`gl-11a-const-fn-recursion-2026-12-19.md`）、21 §269、P-35 为准。

> 用户 2026-12-19：“继续。每轮结束后自动下一轮。直接开40轮” → **主线 R12/40**。台账：`docs/l9.5/mainline-40-rounds-2026-12-19.md`。
> R11 落地 `const fn` 最小可用（`let`/`return`/`if`/`assert` + 嵌套调用；循环/赋值显式 `E-UNSUPPORTED`；调用 fuel=1024、嵌套≤32）。R12 把 `const fn` 的**循环与局部赋值**补上，并加**循环迭代 fuel**；R11 的“循环/赋值不支持”边界由本轮取代（`docs/l9.5/gl-11a-const-fn-2026-12-19.md` §1 的历史描述保留、以本文件为准）。

## 1. 语义（R12 新增）

**新增可用（常量求值器展开）**
- `let mut` + **局部变量赋值**：`x = ...`、`x += ...`（`+= -= *= /= %=` 等复合赋值；复用常量二元运算/位宽语义）；
- **`while cond { ... }`**：每轮求值条件（必须 `bool` 常量）；
- **`for i in a..b { ... }`**（整数范围；按 `start.ty` 的有符号/无符号与位宽比较；左闭右开；循环变量绑定到常量帧）；
- **`loop { ... }`**（靠 `break`/`return` 退出）；
- **`break` / `continue`**（循环内；`return` 在循环/嵌套 `if` 内照常从 `const fn` 返回）；
- 循环体内可用 `assert(cond)`、嵌套循环、`if`、`let`、`const fn` 调用、既有常量表达式方言；
- 典型：`sum_while(10)=45`（`while` + `+=`）、`fact(5)=120`、`sum_for(5)=10`（`for 0..n`）、`find_first(17)=5`（`loop` + `break`）、`with_break(10)=12`（`continue`/`break`）、`sum_assert(4)=6`（循环内 `assert`）；均可作 `const`/`static` 初值、`const _: () = assert(...)`、运行期普通调用。

**边界/限制（如实；全部显式诊断）**
- **循环迭代 fuel**：单次 `const`/`static` 初值求值最多 **4096 次循环迭代**（`while`/`for`/`loop` 每轮扣 1；`ConstEvalCtx.loop_fuel`）；用尽 → `E-UNSUPPORTED`「常量求值超出 fuel 上限（循环迭代预算 4096 次；while 条件一直为真 / loop 无 break/return / for 范围过长）」；测试：`while i < 100000` 与 `loop {}`；
- **调用 fuel 1024 / 嵌套≤32 / 递归显式拒绝** 保持（R11）；递归错误信息更新为「…递归调用暂不支持（R12 支持循环/赋值，递归仍显式拒绝）」（子串不变）；
- **`for-each`（切片/`Vec` 迭代）在常量求值里不支持** → `E-UNSUPPORTED`「const fn 暂不支持 for-each（切片/Vec 迭代；R12 只做整数 for 范围）」（运行期调用不受限）；`for` 非整数范围由 checker 报 `E-TYPE-MISMATCH`；
- **给字段/下标/解引用赋值** → `E-UNSUPPORTED`「const fn 暂不支持给字段/下标/解引用赋值（R12 只支持局部变量赋值）」（如 `a[0] = 3i64`；运行期不受限）；
- **`break`/`continue` 不在循环里** → `E-UNSUPPORTED`「`const fn` 的 break/continue 只能出现在循环里」；
- `unsafe`/`unchecked` 块在常量求值里仍不支持（运行期不受限）；
- **`const fn` 结果仍不能用于数组长度/重复次数**（resolve 层长度求值未接函数调用）；
- 无新诊断码（仍 100）、无新关键字/BI 编号；EBNF 不变（仍 65 条；`while`/`for`/`loop`/`break`/`continue`/赋值语句文法早已存在）；样本不变；`const fn` 语法 R11 已定。

**GAP-28 位置（R12 后）**：`const fn` 现支持 `let`/局部赋值/`return`/`if`/`while`/`for 整数范围`/`loop`/`break`/`continue`/`assert` + 嵌套调用 + 读 const；**剩余**：`const fn` 递归、for-each/切片、`unsafe`、**长度位置**（resolve 未接）、位域（OQ-U-05）、const 泛型（OQ-U-06）、字符串/非零指针初值、长度位置比较/逻辑/浮点求值。**GAP-28 仍 🟡 未关闭；Gate-L 未过、无发布。**

## 2. 实现落点（`crates/l-mir/src/lower.rs`）

- `ConstEvalCtx` 新增 `loop_fuel: u32`；`CONST_LOOP_BUDGET = 4096`；`ConstEvalCtx::new()` 同时置 `fuel=1024, loop_fuel=4096`。
- 新增 `enum ConstFlow { Normal, Return(GlobalInit), Break, Continue }`；`eval_const_fn_body`/`eval_const_block`/`eval_const_stmt` 改为返回 `ConstFlow`（`return` 为 `Return(v)`；`break`/`continue` 为对应 flow；块尾表达式为 `Return(v)`）。
- `eval_const_block` 新增：`HirStmt::Assign`（仅 `HirExprKind::Local`；`const_set_local` 取最近声明槽覆盖）、`HirStmt::AssignOp`（`eval_const_binary(*op, place, value, place, …)` 复用常量二元运算后写回）、`HirStmt::While`（条件 + `loop_fuel` + flow 处理）、`HirStmt::For`（整数范围；`const_int_value`/`int_sext`/`const_int_mask`；`const_bind_loop_local` 每轮更新循环变量）、`HirStmt::Loop`（`loop_fuel` + break/return）、`Break`/`Continue` → flow；`ForEach`/`Unsafe`/`Unchecked` 显式错误。`eval_const_stmt`（`else` 分支）同步支持 `Return`/`Semi`/`Break`/`Continue`/`If`。
- `eval_const_call` 递归/fuel 错误文案按 R12 更新（保留旧测试子串「递归调用暂不支持」「fuel」）；`eval_const_expr`/`eval_const_unary`/`eval_const_binary`/`eval_const_cast`/`eval_const_assert`/`eval_const_enum_variant` 签名不变。
- 未改 checker/codegen：运行期 `const fn` 仍是普通函数（循环/赋值等运行期用法照旧）。
- 测试：`crates/lanc/tests/const_fn.rs`——R11 的 3 项保留 + 新增第 4 项 `const_fn_loops_assignments_and_fuel_run`（`sum_while`/`fact`/`sum_for`/`find_first`/`with_break`/`sum_assert` + 6 const + 6 断言 + 运行期调用；`--check`/`--run` 0）；边界项更新：删除 R11 的 `loop.man`/`assign.man`（现已支持），新增 `loop_fuel`（`while i<100000` →「循环迭代预算 4096」）、`loop_forever`（`loop {}` → 同）、`assign_index`（`a[0] = ...` →「暂不支持给字段/下标/解引用赋值」）、`foreach`（数组 for-each →「暂不支持 for-each」）、`break_outside`（→「break/continue 只能出现在循环里」）；原有非 const 调用/递归/嵌套过深/fuel 1024/const fn 内 assert 假/数组长度/`const fn` 调非 const 仍保留。

## 3. 验证

- 定向（2026-12-19 13:1x）：`cargo test -p lanc --test const_fn` → **4/4 通过**（含新循环/赋值正例 + 更新后的边界）。
- precheck（2026-12-19 13:09–13:13，201.1s）：`l-frontend` **66 passed**（含 `grammar_contract` 4/4、`contract` 6/6）；`checks` 363 passed + 1 ignored + 12 个 const/layout 系（`const_fn` **4**、`layout_generic_len` 3、`layout_in_len` 3、`layout_builtins` 3、`const_assert` 3、`const_enum` 3、`const_static` 6、`const_nested_read` 3、`const_len_expr` 3、`const_array_len` 3、`const_eval_ops` 3、`const_eval_float_cast` 3）= **403 passed / 0 failed / 1 ignored**；`clippy -p l-frontend -p l-hir -p l-mir -p lanc --all-targets -- -D warnings` → **0**；合计 **469 passed / 1 ignored**（21 result 行）。
- **官方本地全量门**（2026-12-19 13:13–13:24；main `b6a384e`（修复 AI 278）+ R12 改动；默认 target、串行、无并发全量门）：**exit 0 / 1406 passed / 0 failed / 6 ignored / 106 result 行 / 614.7s / `QUALITY GATE PASSED`**；fmt 0、clippy 0、Linux musl check 过；QEMU boot smoke 1 + H1 fuzz 1；**门后孤儿 0**（无 `a.out`/`lanc`/`qemu` 残留；temp `a.out` 0）。
  - **并发/窗口如实记录**：修复 AI 278 在门启动前已提交 `b6a384e`（`&dyn Trait` 显示具体 trait 名；`dap 49`、`bin 61→62`，+1）→ 门内 `bin` 为 **62**、`dap` 为 **49**；修复 AI 279 在门运行中提交 `47c70f1`（`ci.yml` arm64 矩阵）与 `f947c0c`（CI 证据 + 待修清单，**仅 CI/文档，无代码/测试改动**）→ R12 提交在其上，**代码/测试树与门树一致**（测试计数不变）；**1406 = 1404（R11 门）+ 278 `bin +1` + R12 `const_fn` 3→4 的 +1**。
- **CI**：R10 `50444866797` success；R11 `50446948545` **success**；276 `50444146625` success；277 `50445599110` success；278 `50447105407` **success**；279 `50448592567`/`50448348753`（in_progress，待 R13 核对）；R12 推送后触发（HEAD 为本轮状态提交；写稿时 pending；R13 核对回填）。
- **孤儿清理/提交**：**门后孤儿 0**（清理前后候选：仅 DSH 自身进程；未杀任何测试进程；temp `a.out` 0）；提交 **`4404dd4`**（feature/docs：`lower.rs` + `const_fn.rs`（3→4）+ R11 证据 R12 更新说明 + P-28 + 05/06/08/17/22/三环镜像 + 手册；11 文件 +388/−79；在修复 AI 279 `f947c0c` 之上）；状态提交（本证据/台账/21/交接/HANDOFF/manifest + hash 回填）见 `git log`。

## 4. 下一步（R13 主线继续）

- **R13**：GL-11a 收口/审计与剩余推进：①`const fn` **长度位置**（resolve 层长度求值接 const fn；或评估在布局稳定后求值）与 for-each/递归策略；②修复 AI 277 交主线的 3 个核心缺口（`&dyn Trait` 字段/payload `E-TYPE-UNKNOWN`、`Vec<&dyn Trait>` 误报 `E-DOUBLE-DROP`、`&dyn Fn` 字段/Vec 元素调用限制）评估/推进；③按 OQ-U-05/06 出位域/const 泛型设计稿；之后 P0 GAP-03/07/25 → GL-11b/c/d → GL-11f–k → GL-08/09/10/手册/契约。
- 边界：Gate-L 未过、无发布；GAP-28 🟡；P0 GAP-03/07/25；诊断码 100。
- 证据/台账：本文件、`docs/l9.5/mainline-40-rounds-2026-12-19.md`、21 §262；`HANDOFF.md`、`status/manifest.json`、`KNOWN_PITFALLS.md` P-28。
