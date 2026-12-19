# GL-11a 主线 R6（2026-12-19）：枚举值作 `const`/`static` 初值与读取

> 用户 2026-12-19：“继续。每轮结束后自动下一轮。直接开40轮” → **主线 R6/40**。台账：`docs/l9.5/mainline-40-rounds-2026-12-19.md`。
> R1–R5：`const`/`static` 初值支持标量、数组、结构体（可嵌套）；枚举初值一直报「枚举初值暂不支持」，`const` 读只支持标量/数组/结构体。本轮补**枚举值**：unit 变体、带载荷变体、数组/结构体里含枚举、prelude `Option`/`Result`，并让 `const` 读与 `static` 初值都可用。

## 1. 语义（本轮实现）

**支持**
- `const` / `static` 初值：
  - unit 变体：`const RED: Color = Color::Red`、`static mut S_COLOR: Color = Color::Blue`；
  - 带载荷变体：`Msg::Move(9i64)`、`Msg::Pair(3i64, 4i64)`；
  - 载荷可为标量、结构体（`Msg::Point(Point(5, 6))`）、数组（`Msg::Arr([7, 8])`）、嵌套枚举（`Msg::Wrap(Color::Blue)`）；
  - prelude：`Option::Some(7i64)`/`Option::None`、`Result::Ok(5i64)`/`Result::Err(2i64)`；
  - `const` 引用链（`const CHAIN: Color = GREEN`、`const CHAIN_MSG: Msg = MOVE9`）；
  - 含枚举的聚合：`[Color; 3]`、`[Msg; 2]`、`Holder { c: Color, m: Msg }`、`[Option<i64>; 3]`、`[Result<i64, i64>; 2]`；
  - `[v; N]` 重复（`[Color::Blue; 3]`）与全零（tag 0）压缩为 `zeroinitializer`。
- `const` 读取：`let c: Color = RED`、传参 `score(c)`/`msg_score(MOVE9)`、`match GREEN`（直接 match 常量）、数组/结构体里的枚举（`h.c`、`h.m`、`am[1]`）、嵌套枚举载荷（`Msg::Wrap(Color::Blue)` → `match Msg::Wrap(c)`）；
- `static mut` 读取：`static mut` 名字在表达式里是 `*mut T`，读用 `*S_MSG` / `(*S_OPTS)[i]`（与既有 static 规则一致）；`match *S_MSG { Msg::Move(x) => x, _ => 0 }` 等。
- **错误/边界（如实）**：
  - 枚举载荷初值含字符串/函数调用等非常量：`E-UNSUPPORTED`「`const X` 的初值必须是常量（字符串初值暂不支持 / 函数调用不是常量）」；
  - 指针载荷的 `const` 读取：`E-UNSUPPORTED`「`const BP` 的类型目前不能在函数体里读取（R6 支持标量/数组/结构体/枚举，可任意嵌套；指针/元组等留后续）」（声明/初始值求值本身允许；`static` 指针载荷可用但 `const` 读取边界如实报错）；
  - 枚举/类型不匹配（`const C: Color = Msg::Quit`、`const C: Color = 1i64`）：checker 报 `E-TYPE-MISMATCH`；
  - `==`/`!=` 对枚举仍不允许（既有规则，不是本轮引入）；String/Vec 载荷仍非 const；非零指针初值、函数调用初值仍不支持。
- **无新诊断码（仍 99）、关键字、属性、内建名、EBNF/样本变更**。

**实现约定（关键）**
- 初值统一表示：`GlobalInit::Aggregate([Int(tag), payload 字段…])`（tag 固定 u32 在前，其后是 payload 字段；`eval_const_enum_variant`）。
- 读取：`const_value_rvalue` 的 `TyData::Enum` 分支构造 `Rvalue::Aggregate { ty: enum, fields: [tag, payload…] }`，与直接构造 `Msg::Move(9)` 的 MIR 相同（match/`EnumTag`/`EnumPayload` 零改动）；嵌套枚举/数组/结构体字段用 R5 的 `const_field_operand`（内层临时局部）。
- 全局初值：`global_init_text` 的 `TyData::Enum` 分支把 tag + payload 字段编码成 `{ i32 tag, [P x i8] 字节, [0 x i64/i128] zeroinitializer }`；`init_const_bytes` 按布局把标量（小端）/数组/结构体/嵌套枚举写进字节区（payload 字段偏移用 `enum_payload_field_offset`）。
- **同时修了枚举 LLVM 类型与布局不一致（P-22）**：原 `%enum.N = type { i32, [round_up(size-4, align) x i8] }`（如 `Option<i64>` 是 20 字节/align 4，而 `layout_of` 是 16/align 8）→ 含枚举的数组步长/结构体字段偏移/全局初值错位（`S_OPTS[2]` 读到错值），现改为 `{ i32, [size-4 x i8] }` + 零长对齐标记（align 8→`[0 x i64]`，16→`[0 x i128]`）；payload 区固定为字节 `4..size`；`layout_of` 不变（tag 4 + payload）。已有 `repr_align_on_enum_reaches_codegen`（alloca align 16）保持通过。
- 小端假设：x86_64/aarch64/riscv 目标均小端；`init_const_bytes` 用 `to_le_bytes`。

## 2. 实现落点

- `crates/l-mir/src/lower.rs`：
  - `eval_const_expr`：新增 `eval_const_enum_variant`（unit 变体 `PreludeVariant`/`Variant`；带载荷 `Call` + `PreludeVariant`/`Variant`）；校验期望类型/变体/字段数；`GlobalInit::Aggregate([Int(tag), payload…])`；
  - `const_value_rvalue`：新增 `TyData::Enum` 分支（`Zero` = tag 0 + payload 零；读取边界消息更新为 R6）；`const_field_operand` 把 `Enum` 纳入嵌套聚合（临时局部）。
- `crates/l-codegen-llvm/src/ty.rs`：`%enum.N` 类型改为 `{ i32, [size-4 x i8], [0 x i64/i128] }`（与布局一致；P-22）。
- `crates/l-codegen-llvm/src/emit.rs`：`global_init_text` 枚举初值（tag + payload 字节 + 对齐标记）；新 `init_const_bytes`（标量/数组/结构体/嵌套枚举 → 小端字节）。
- 新 `crates/lanc/tests/const_enum.rs`（3 测试）：
  1. `enum_consts_run`：unit/载荷（标量/结构体/数组/嵌套枚举）const、`const` 引用链、数组/结构体含枚举、`match 常量`/直接传参；返回 0；
  2. `enum_consts_static_and_prelude_run`：`static mut` 枚举初值（含数组/结构体/嵌套枚举/引用链）、`Option`/`Result` 常量与数组、`static mut` 读取（`*S_*`/`(*S_OPTS)[i]`）、`Option::Some`/`Result::Err` 直接构造；返回 0；
  3. `enum_const_boundaries_are_diagnostics`：字符串载荷/函数调用载荷（`E-UNSUPPORTED` + 常量原因）、指针载荷 `const` 读取（`E-UNSUPPORTED` + 读取边界）、错误枚举/错误初值类型（`E-TYPE-MISMATCH`）。

## 3. 验证

- 定向（2026-12-19 11:15–11:20）：`cargo test -p lanc --test const_enum` → **3/3 通过**（首次运行暴露 `S_OPTS[2]` 错值 → 定位枚举 LLVM 类型与布局不一致，修 `ty.rs`/初值编码后通过；补 `[Color::Blue; 3]`/`[Color::Red; 2]`/`[Msg::Move(5); 2]` 与 `static` 重复测试后重跑仍 3/3）；`clippy -p l-mir -p l-codegen-llvm -p lanc --all-targets -- -D warnings` → **0**（`eval_const_enum_variant` 8 参按项目既有惯例 `#[allow(clippy::too_many_arguments)]`）。
- 定向回归（2026-12-19 11:15–11:19，precheck）：`l-types` + `l-codegen-llvm` **89 passed**；`checks` **363 passed + 1 ignored**；`const_enum` 3、`const_nested_read` 3、`const_static` 6、`const_len_expr` 3、`const_array_len` 3、`const_eval_ops` 3、`const_eval_float_cast` 3 → 合计 **476 passed / 0 failed / 1 ignored**（19 result 行）；`const_static_repair` 未含在 precheck（门包含）。
- **官方本地全量门**（2026-12-19 11:20–11:29；main `d70abe2`（Lead 文档；含修复 AI 272 `19f95f7`）+ R6 改动；默认 target、串行、无并发全量门）：**exit 0 / 1379 passed / 0 failed / 6 ignored / 101 result 行 / 482.4s / `QUALITY GATE PASSED`**；fmt 0、clippy 0、Linux musl check 过；QEMU boot smoke 1 + H1 fuzz 1；**门后孤儿 0**（无 `a.out`/`lanc`/`qemu` 残留；temp `a.out` 0）。1379 = R5 1375 + 修复 AI 272（`dap 40→41`，+1）+ R6 3（`const_enum` 新测试二进制；其余 const 系计数不变）。
- **CI**：R5 CI `50436053284` **completed/success**；修复 AI 272 `19f95f7` 及 Lead 文档 CI（`50436285314`/`50436287431`/`50436340232`）写稿时 in_progress；R6 推送后触发（HEAD 为本轮状态提交；写稿时 pending；R7 核对回填）。
- **提交**：`f5412d3`（feature/docs：代码+测试+P-22+手册+05/08/17/22/三环镜像）；状态提交（本证据/台账/21/交接/HANDOFF/manifest + hash 回填）见 `git log`。

## 4. 下一步（R7 主线继续）

- **R7：编译期断言**（先核对 05/08 设计：`static_assert`/`#[assert]`？当前无语法；按 08 §5.7 与设计文档决定最小可用形态与诊断）；
- 之后 R8–R10 位域/寄存器布局、R11 `const fn`/fuel、R12 GL-11a 收口审计；再 P0 GAP-03/07/25 → GL-11b/c/d → GL-11f–k → GL-08/09/10/手册/契约。
- 边界：Gate-L 未过、无发布；GAP-28 🟡；P0 GAP-03/07/25。
- 证据/台账：本文件、`docs/l9.5/mainline-40-rounds-2026-12-19.md`、21 §256；`HANDOFF.md`、`status/manifest.json`、`KNOWN_PITFALLS.md` P-22。
