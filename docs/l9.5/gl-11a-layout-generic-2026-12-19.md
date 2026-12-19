# GL-11a 主线 R10（2026-12-19）：布局内建泛型收口 + GAP-28 对照审计（位域/const 泛型登记 OQ）

> 用户 2026-12-19：“继续。每轮结束后自动下一轮。直接开40轮” → **主线 R10/40**。台账：`docs/l9.5/mainline-40-rounds-2026-12-19.md`。
> R9 的 `ensure_nominal_ready` 只认 `type_names` 里的**用户名义类型**；`Option<T>`/`Result<T,E>` 是内建泛型枚举实例（不在 `type_names`、布局在实例化时缓存）→ 在结构体字段长度里 `size_of::<Option<i64>>()` / `size_of::<Option<After>>()`（前向）会报「无法确定」或读到旧布局。R10 修这个收口缺口，并做 GAP-28 逐项对照审计、把“位域/const 泛型”的设计缺口正式登记 OQ。

## 1. 语义（本轮修复/补齐）

**内建泛型布局进长度上下文（R10 修复）**
- `size_of::<Option<i64>>()` = 16、`Result<i64, u8>` = 16、`Option<After>` = 16、`Result<After, u8>` = 16、`Option<[After; 2]>` = 24、`Option<Vec<u8>>` = 32、`Option<Option<i64>>` = 24、`Option<Regs>` = 24、`Result<Regs, u8>` = 24（Regs = 16/8；Option/Result 布局 = tag 4 + payload：`payload_offset = round_up(4, payload_align)`，尾部按 align 补齐）。
- **前向引用**：`struct FwdOpt { a: [u8; size_of::<Option<After>>()] }`、`FwdResult`、`FwdArrOpt`（`Option<[After; 2]>`）写在 `After` 前——按值 DFS 到 `After` → 按需填 → 刷新 `After` 与 Option/Result 实例布局 → 取 `layout_of`；
- **枚举载荷**：`enum E { A([u8; size_of::<After>()]), B(u64) }`（写在 `After` 前）可用；`E` 16/8（payload 8、align 8、tag 4 → payload_offset 8；A 载荷 8/1、B 载荷 8/8 → max 8）；
- **重复次数**：`[0u8; size_of::<Regs>()]`、`[1u8; align_of::<Regs>()]`、`[7u8; offset_of(Regs, data)]` 可用（与数组类型同一个 `resolve_const_len_expr`/`eval_len_value` 求值器；R9 已同源，R10 补测试）；
- **`const` 长度**：`const N: usize = size_of::<Option<After>>()` 作字段长度（`struct ConstOptBuf { a: [u8; N], b: [u8; N - 8] }` 写在 `After` 前）可用 → 24；
- **内建泛型 + 前向/嵌套**：`Option<Option<i64>>`、`Option<Vec<u8>>`、`Option<[After; 2]>` 的按值依赖都被 DFS 覆盖并 refresh 到稳定（`refresh_ids` 与用户 `type_names` 一起反复 `refresh_nominal`）。

**边界（如实）**
- 自引用经由内建泛型/枚举载荷：`struct SelfRef { a: [u8; size_of::<Option<SelfRef>>()] }`、`Result<SelfRef, u8>`、`enum E { A([u8; size_of::<E>()]) }` → `E-UNSUPPORTED`「无法确定」（正在填 → false；绝不给未填完的 0 布局）；
- `Option<Missing>` 在长度上下文 → `E-TYPE-UNKNOWN`；`offset_of(Option<i64>, x)` 在长度上下文 → `E-UNSUPPORTED`「`offset_of` 的第一个参数必须是结构体类型」；
- 无新诊断码（仍 **100**）、无新关键字/BI 编号/EBNF 规则（仍 65）、无新样本（无新语法）；旧 `size_of(T)` 仍 `E-RESOLVE-UNDEFINED`；
- **仍未做**：长度位置的比较/逻辑/浮点常量求值；字符串/非零指针/指针载荷静态初值；`const fn`/fuel；**位域**；**const 泛型**。

## 2. GAP-28 逐项对照审计（2026-12-19 主线 R10）

| GAP-28 子项（22/17/05/08） | 状态 | 证据 | 剩余 |
|---|---|---|---|
| `const` 读取（标量/数组/结构体/枚举，任意嵌套） | ✅ R1–R6 | `const_enum.rs`、`const_nested_read.rs`、`const_static.rs` | 指针/元组等仍 `E-UNSUPPORTED` |
| 常量运算（整数/bool/char/浮点/`as`/比较/逻辑） | ✅ R1–R2（表达式/初值） | `const_eval_ops.rs`、`const_eval_float_cast.rs` | 长度位置比较/逻辑/浮点未做 |
| `static`/`const` 聚合/枚举初始化 | ✅ R5–R6 | `const_static.rs`、`const_enum.rs` | 字符串/非零指针/指针载荷常量未做 |
| 数组长度/重复次数常量表达式 | ✅ R3/R4/R9/R10 | `const_len_expr.rs`、`const_array_len.rs`、`layout_in_len.rs`、`layout_generic_len.rs` | —（长度位置比较/逻辑仍缺） |
| 编译期断言 `const _: () = assert(cond)` | ✅ R7 | `const_assert.rs`；`E-ASSERT-FAILED`（诊断码 100） | 消息参数/调用/除零仍 `E-UNSUPPORTED` |
| 布局内建 `size_of`/`align_of`/`offset_of` | ✅ R8/R9/R10 | `layout_builtins.rs`、`layout_in_len.rs`、`layout_generic_len.rs` | `offset_of` 仅结构体直接字段；`Format` 不可命名 |
| 寄存器布局（`#[repr(C)]`/packed/align + 偏移断言） | ✅ R9 | `layout_in_len.rs` 26 断言（UartRegs/RegBlock/PackedReg/AlignedReg/RegFile/RegFileBuf） | 位域未做 |
| **位域**（字段级位宽） | ⬜ **设计缺口** | 05/06/12 只有能力名，无语法/布局/读写细则 | **OQ-U-05**（19 §4.10）：先定语法（如 C 式 `field: u8 : 3`）、存储单元/端序/对齐、读写/取址/`const`·`static` 初值、与 `#[repr(C)]`/packed/align 的关系、MMIO/Volatile、`offset_of`/`size_of` 语义 |
| **const 泛型** | ⬜ **设计/前置缺口** | 05 §3.12 明说 `Buffer<const N: usize>` 未支持；06 §3.3 要求 `N` 参与类型身份 | **OQ-U-06**：依赖用户泛型（GL-04b，未做）；`const` 参数语法/类型身份/单态化/数组长度参与；需先定泛型最小可用集 |
| **`const fn` / fuel** | ⬜ 未做 | 05 L229「`const fn` 不支持」；08 L669/683 受限语义已写、语法缺失；T-08-10（P2） | 计划 **R11**：`const fn` 语法/求值器/递归/循环 fuel/无副作用约束 |
| 常量折叠 / `LibConst` / 字符串与指针静态初值 | ⬜ 部分 | 08 §5.7；`const_*` 测试 | 后续轮 |

**审计结论**：GAP-28 仍 **🟡 部分**、**未关闭**；GL-11a 主线在 R1–R10 已落地：常量读取/运算/比较/断言、数组长度与布局内建（含泛型/前向/寄存器）、静态聚合/枚举初始化；**剩余为位域（待设计 OQ-U-05）、const 泛型（待设计/前置 OQ-U-06）、`const fn`/fuel（R11）、字符串/非零指针初值、长度位置的比较/逻辑/浮点求值**。Gate-L 未过、无发布。

## 3. 实现落点

- `crates/l-hir/src/resolve.rs`：`ensure_nominal_ready` 的 `TyData::Struct`/`TyData::Enum` 分支——`nominal_name(t)` 为 `Some` 走用户名义类型（filling 检查/按需 fill）；为 `None` 视为**内建泛型实例**（`Option`/`Result`，无用户 AST）→ 记入 `refresh_ids`，仍按值继续遍历字段；DFS 后把 `refresh_ids` 与用户 `type_names` 一起反复 `refresh_nominal` 到稳定（上限 `ids.len()+refresh_ids.len()+1`）。自引用/环仍由 `filling_types` 拦截 →「无法确定」。`layout_in_len_value` 不变（值来源仍 `layout_of`/`field_by_name`）。
- 测试：新 `crates/lanc/tests/layout_generic_len.rs`（3 项）：
  1. `builtin_generic_layouts_in_array_lengths_run`：`Option<i64>`/`Result<i64,u8>` 16、`Option<After>`/`Result<After,u8>` 16（前向）、`Option<[After;2]>` 24、`Option<Vec<u8>>` 32、`Option<Option<i64>>` 24、`Option<Regs>`/`Result<Regs,u8>` 24、`FwdOpt`/`FwdResult`/`FwdArrOpt`、`Buf` 64 + 局部数组；`--check`/`--run` 0；
  2. `generic_layout_in_repeat_enum_and_const_lengths_run`：`const N = size_of::<Option<After>>()` 写在前向字段长度；枚举载荷 `[u8; size_of::<After>()]` 前向；重复次数 `[0u8; size_of::<Regs>()]`/`[1u8; align_of::<Regs>()]`/`[7u8; offset_of(Regs, data)]`、`static mut [u8; align_of::<Regs>()]`；`ConstOptBuf` 24、`E` 16/8；`--check`/`--run` 0；
  3. `generic_layout_in_len_boundaries_are_diagnostics`：5 负例（`Option<SelfRef>`、`Result<SelfRef,u8>`、枚举自引用、`Option<Missing>`、`offset_of(Option<i64>, …)`）。
- 旧套件回归：`layout_builtins` 3/3、`layout_in_len` 3/3、`layout_generic_len` 3/3。

## 4. 验证

- 定向（2026-12-19 12:3x）：`cargo test -p lanc --test layout_generic_len --test layout_in_len --test layout_builtins` → **3/3 + 3/3 + 3/3 通过**。
- precheck（2026-12-19 12:27–12:31，198.5s）：`l-frontend` **66 passed**（含 `grammar_contract` 4/4、`contract` 6/6）；`checks` 363 passed + 1 ignored + 11 个 const/layout 系（`layout_generic_len` 3、`layout_in_len` 3、`layout_builtins` 3、`const_assert` 3、`const_enum` 3、`const_static` 6、`const_nested_read` 3、`const_len_expr` 3、`const_array_len` 3、`const_eval_ops` 3、`const_eval_float_cast` 3）= **399 passed / 0 failed / 1 ignored**；`clippy -p l-frontend -p l-hir -p l-mir -p lanc --all-targets -- -D warnings` → **0**；合计 **465 passed / 1 ignored**（20 result 行）。
- **官方本地全量门**（2026-12-19 12:31–12:42；main `73d135a` + R10 改动（门启动时修复 AI 276 尚未提交）；默认 target、串行、无并发全量门）：**exit 0 / 1399 passed / 0 failed / 6 ignored / 105 result 行 / 649.1s / `QUALITY GATE PASSED`**；fmt 0、clippy 0、Linux musl check 过；QEMU boot smoke 1 + H1 fuzz 1；**门后孤儿 0**（无 `a.out`/`lanc`/`qemu` 残留；temp `a.out` 0）。
  - **并发窗口如实记录**：门 12:31 启动；修复 AI 276 在 12:36 提交 `44480ab`（仅测试：`tests/dap.rs` +365 行；**无生产代码改动**；`dap 45→47`，+2；`bin` 仍 61）；门内晚编译的 `dap` 测试为 **47**（编入 276 的 +2）→ **门树 = `44480ab` + R10 `30fc699` = 最终树**；**1399 = 1394 + R10 3 + 276 2**。
- **CI**：R8 CI `50441624129` **success**；R9 CI `50443119209`（核对/回填）；275 CI `50442736254` **success**；276 CI 推送后触发（待核对）；R10 推送后触发（HEAD 为本轮状态提交；写稿时 pending；R11 核对回填）。
- **孤儿清理/提交**：**门后孤儿 0**（清理前后候选：仅 DSH 自身进程；未杀任何测试进程；temp `a.out` 0）；提交 **`30fc699`**（feature/docs：`resolve.rs` + 新 `layout_generic_len.rs` + 05/06/08/17/19/22/三环镜像 + P-26 + 手册）；状态提交（本证据/台账/21/交接/HANDOFF/manifest + hash 回填）见 `git log`（在修复 AI 276 `44480ab` 之上）。

## 5. 下一步（R11 主线继续）

- **R11**：`const fn` 最小可用形态 + fuel（05 L229/08 §5.7/T-08-10）：先核对设计（受限：无 I/O/分配/副作用；fuel 防死循环）；可先做**无循环无递归**的受限 `const fn`（调用在常量求值器中展开；参数绑定/return/表达式体；调用深度/步数 fuel 上限；非 const 上下文普通调用不受限），或按设计先做语法/检查/普通调用的最小闭环再逐轮补 const 求值；同时继续位域/const 泛型 OQ 设计推进（OQ-U-05/06）。
- **R12**：GL-11a 收口审计（GAP-28 逐项复核 + 位域/const 泛型设计裁决/实现）。
- 边界：Gate-L 未过、无发布；GAP-28 🟡；P0 GAP-03/07/25；诊断码 100。
- 证据/台账：本文件、`docs/l9.5/mainline-40-rounds-2026-12-19.md`、21 §260；`HANDOFF.md`、`status/manifest.json`、`KNOWN_PITFALLS.md` P-26、19 §4.10 OQ-U-05/06。
