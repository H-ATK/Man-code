# GL-11a 主线 R5（2026-12-19）：嵌套聚合 `const` 读取

> 用户 2026-12-19：“继续。每轮结束后自动下一轮。直接开40轮” → **主线 R5/40**。台账：`docs/l9.5/mainline-40-rounds-2026-12-19.md`。
> R1–R4：`const` 读只支持标量 + **单层聚合**（数组元素/结构体字段均为标量）；`static` 初值早已支持嵌套。本轮把 `const` 读改成**递归**：数组里数组/结构体、结构体里数组/结构体、数组里结构体里数组…都能在函数体里读取/传参/返回/进 `static` 初值。

## 1. 语义（本轮实现）

**支持（`const` 读，任意嵌套）**
- 数组/结构体任意嵌套：`[[i64; 2]; 2]`、`[[u8; 2]; 2]`（零初始化）、`[Pair; 2]`、`[[Pair; 2]; 2]`、`Block { tag, xs: [i64; 2], pair: Pair }`、`Holder { items: [Pair; 2], nested: [[u8; 2]; 2] }`；
- `const` 引用链到嵌套常量（`const COPY: [[i64; 2]; 2] = NESTED` 再读 `COPY`）；
- 直接使用：`NESTED[1][0]`、`PAIR.y`、`PAIRS[1].x`（对 const 直接索引/取字段：`lower_place` 把 const 表达式物化成临时后投影）；
- 作为函数实参（`sum(NESTED)`）、函数返回值（`return NESTED`）、同类型局部初值、以及 `static` 初值引用（`static mut S_NESTED: [[i64; 2]; 2] = NESTED`）；
- 零初始化嵌套：`const ZZ: [[u8; 2]; 2] = [[0u8; 2]; 2]`（顶层 `Zero` 递归展开为全零聚合）与 `[0u8; N]` 元素/字段。

**降级方式（关键）**
- `ConstValue` 只有标量；嵌套聚合不能塞进 `Operand::Constant`。
- `const_value_rvalue` 改为**递归 + `&mut self`**：
  - 标量 → `Rvalue::Const`；
  - 数组/结构体 → `Rvalue::Aggregate`；字段/元素：
    - 标量 → `Operand::Constant`；
    - **嵌套聚合** → 先递归降成内层 `Aggregate`，用 `new_live_temp(ty)` + `Assign` 物化到临时局部，再 `Operand::Copy` 引用；
  - 外层用 `aggregate(ty, fields)` 做与字面量一致的 move 标记。
- 与嵌套数组/结构体字面量的降级模式相同（字面量走 `lower_operand` 的"临时局部"路径）；临时局部用 `new_live_temp` 保证 MIR 验证器看到 `StorageLive`。
- 布局/借用/codegen/verify 的 `Aggregate` 处理不变（MIR 多出内层 `Assign` + 外层 `Aggregate`）。

**仍不支持（边界，如实记录）**
- 指针/引用 `const` 读：`const P: *mut u8 = 0i64 as *mut u8; let p = P` → `E-UNSUPPORTED`（声明本身允许，读时拒绝；可放 `static` 初值用）；
- 含指针的聚合读：`[*mut u8; 2]`、`struct { p: *mut u8, n: i64 }` 的 `const` 读取 → 同一 `E-UNSUPPORTED`；
- 枚举/元组/函数指针/原子/Cap/String/Vec 等 `const` 值（初始化本身也多数未支持；枚举常量留 R6）；
- 错误信息：`` `const {name}` 的类型目前不能在函数体里读取（R5 支持标量/数组/结构体，可任意嵌套；指针/枚举/元组等留后续） ``（不静默丢弃；`--check` 也包含 MIR 降级，故读取边界在 `--check` 就能看到）。
- 不新增诊断码（仍 99）、关键字、属性、内建名、EBNF/样本变更；checker/parser/codegen 未改。

## 2. 实现落点

- `crates/l-mir/src/lower.rs`：
  - `lower_const`：更新不支持读取的错误信息/help；
  - `const_value_rvalue(&mut self, ty, init)`：递归处理数组/结构体（`TyData` 先 clone 再 match，避免 `&self.types` 借用与 `&mut self` 冲突）；`Zero` 递归展开；
  - 新 `const_field_operand(&mut self, ty, init)`：标量 → `Operand::Constant`；嵌套聚合 → `const_value_rvalue` + `new_live_temp` + `Assign` + `Operand::Copy`；
  - 注释更新（R5 语义/临时局部模式）。
- `crates/lanc/tests/const_static.rs`：头注释更新（嵌套读 R5 起支持）；原 `const_nested_read` 负例（现合法）替换为指针读负例 `const_pointer_read.man`（`E-UNSUPPORTED` +「目前不能在函数体里读取」）。
- 新 `crates/lanc/tests/const_nested_read.rs`（3 测试）：
  1. `nested_const_reads_run`：嵌套数组/零数组/数组结构体/二维结构体数组/结构体含数组+结构体/结构体含结构体数组+嵌套数组/`const` 引用链到嵌套常量；逐项索引/字段校验；返回 0；
  2. `nested_const_direct_and_static_run`：`NESTED[1][0]`、`PAIR.y`、`PAIRS[1].x` 直接读；`sum(NESTED)` 传参；`make()` 返回 `NESTED`；`static mut` 三个（嵌套数组/结构体数组/结构体）从嵌套 const 初始化并指针读回；返回 0；
  3. `nested_const_read_boundaries_are_diagnostics`：指针/指针数组/含指针结构体 3 个负例（`E-UNSUPPORTED` + 读取边界消息）。

## 3. 验证

- 定向（2026-12-19 10:5x）：`cargo test -p lanc --test const_nested_read --test const_static` → **9/9 通过**（3 + 6）；`clippy -p l-mir` 0。
- 官方本地全量门（两次，均 `QUALITY GATE PASSED`）：
  - **首跑**（10:50–11:01，581.9s）：exit 0 / **1374 passed** / 0 failed / 6 ignored / 100 result 行——发生在修复 AI 271 提交窗口：编译含其 `dap` +2（`running 40 tests`）、未含其 `bin` +1（271 在门编译后提交 `e695469`）；R5 自身 3 项与 checks/const 系全过。
  - **复跑**（11:01–11:10；`ee0d528`（R5）在 `e695469` 之上、干净工作树；默认 target、串行）：**exit 0 / 1375 passed / 0 failed / 6 ignored / 100 result 行 / 516.4s / `QUALITY GATE PASSED`**；fmt 0、clippy 0、Linux musl check 过；QEMU boot smoke 1 + H1 fuzz 1；**门后孤儿 0**（无 `a.out`/`lanc`/`qemu` 残留）。1375 = R4 1369 + 修复 AI 271（`dap 38→40`/`bin 58→59`，+3）+ R5 3。
- **CI**：R4 CI run `50433842462` **completed/success**（release `50433842428` success）；R5 推送后触发（HEAD 为本轮状态提交；写稿时 pending；R6 核对回填）。
- **提交**：`ee0d528`（feature/docs：代码+测试+P-21+手册+05/08/17/19/20/22/三环镜像）；状态提交（本证据/台账/21/交接/HANDOFF/manifest + hash 回填）见 `git log`（期间 Lead 另提交 `79b672a`/`3fa37f2` 文档，不改代码；状态提交在其之上）。

## 4. 下一步（R6 主线继续）

- **R6：枚举值作 `const`/`static` 初值与读取**（先核对 05/08/12/22 对枚举常量的设计：unit 变体 vs 带载荷变体；当前 `eval_const_expr` 对 `PreludeVariant`/`Variant` 报「枚举初值暂不支持」）；
- 之后 R7 编译期断言（先核对设计）、R8–R10 位域/寄存器布局、R11 `const fn`/fuel、R12 GL-11a 收口审计；再 P0 GAP-03/07/25 → GL-11b/c/d → GL-11f–k → GL-08/09/10/手册/契约。
- 边界：Gate-L 未过、无发布；GAP-28 🟡；P0 GAP-03/07/25。
- 证据/台账：本文件、`docs/l9.5/mainline-40-rounds-2026-12-19.md`、21 §255；`HANDOFF.md`、`status/manifest.json`、`KNOWN_PITFALLS.md` P-21。
