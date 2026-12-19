# GL-11a 主线 R9（2026-12-19）：布局内建进数组长度 / 长度上下文 + 寄存器布局证据

> 用户 2026-12-19：“继续。每轮结束后自动下一轮。直接开40轮” → **主线 R9/40**。台账：`docs/l9.5/mainline-40-rounds-2026-12-19.md`。
> R8 已实现 `size_of::<T>()`/`align_of::<T>()`/`offset_of(T, field)`（06 §3.3.6；BI-12/13/14），但**数组长度/长度上下文暂不支持**（`[u8; size_of::<S>()]`、`const N = size_of::<S>(); [u8; N]` → `E-UNSUPPORTED`）；06 §3.3.6 “const 语义：可进数组长度”与寄存器布局（`#[repr(C)]`/packed/align + `offset_of`）还缺。R9 补齐。

## 1. 语义（本轮实现）

**可用形式（长度上下文）**
- 直接：`[u8; size_of::<S>()]`、`[u8; align_of::<S>()]`、`[u8; offset_of(S, f)]`、`[u8; size_of::<S>() + 1]`；
- 经 `const`：`const N: usize = size_of::<S>(); [u8; N]`、`[u8; N + 1]`；
- 出现位置：**结构体字段**、`static`/`static mut`、函数参数、局部 `let`、`const` 数组类型；`const ZEROS: [u8; size_of::<Regs>()] = [0u8; 16]`；数组重复 `[0u8; size_of::<S>()]` 同源（同一长度求值器）；
- **前向引用可用**：`struct Fwd { data: [u8; size_of::<After>()], pad: [u8; align_of::<After>()] }` 写在 `struct After` 之前——resolve 在求长度时按需先填目标（及其按值包含的 struct/enum）字段并刷新布局，再取 `layout_of`/`field_by_name`；
- **自引用/互相依赖报错**：`struct SelfRef { data: [u8; size_of::<SelfRef>()] }`、`struct A { b: [u8; size_of::<B>()] } / struct B { a: [u8; size_of::<A>()] }` → `E-UNSUPPORTED`「布局内建在数组长度/长度上下文中无法确定：目标（或按值包含的类型）正在填充或循环依赖…」——**宁可报错，绝不返回未填完的 0 布局**；
- **值来源不变**：仍只走 `crates/l-types::layout_of` / `field_by_name`（R8 同一来源）；`Format` 无布局/不可命名；`offset_of` 仅结构体直接字段；
- **寄存器布局证据**：`#[repr(C)]` 寄存器块（`UartRegs` 12/4；`RegBlock` 24/8；ctrl/status/data/flags 偏移 0/4/8/16）、`#[repr(packed)]`（5/1；b 偏移 1）、`#[repr(align(16))]`（16/16）、组合 `RegFile`（40/8；block 偏移 16）、`RegFileBuf`（88/8；regs 偏移 40 = `size_of::<RegFile>()`）、`[RegBlock; 2]`（48）——全部以 `const _: () = assert(...)` 固定；与 `l-types` → clang 交叉验证期望一致（06 §3.3.7 既有自动化）。

**边界（如实）**
- 自引用/循环依赖 → `E-UNSUPPORTED`（见上）；值依赖环（A 含 B、B 含 A）仍由既有 `detect_value_cycles` 拒绝；
- `offset_of` 非结构体/未知字段在长度上下文 → `E-UNSUPPORTED`（消息「`offset_of` 的第一个参数必须是结构体类型」/「结构体没有字段 `…`」；由长度求值器统一映射，不是 `E-FIELD-UNKNOWN`/`E-TYPE-MISMATCH`——后者只在非长度表达式路径报）；
- 未知类型/`Format` 在长度上下文 → `E-TYPE-UNKNOWN`；`size_of(T)` 旧写法仍 `E-RESOLVE-UNDEFINED`；
- 长度里的比较/逻辑/浮点常量求值、字符串/非零指针初值、const 泛型、位域、`const fn`/fuel 仍未做；
- **无新诊断码**（仍 100）、**无新关键字/BI 编号**；EBNF 仍 65 条（`ArrayType = "[" Type ";" Expr "]"` 已覆盖长度表达式；`LayoutExpr` R8 已有）；新增样本 G-S-35（`[u8; size_of::<i64>()]` accept）；`grammar_contract` 通过。

## 2. 实现落点（`crates/l-hir/src/resolve.rs`）

- `Resolver` 新增：`struct_asts`/`enum_asts`（predeclare 时保留声明 AST 克隆，按需填充）、`filling_types`（正在填标记）；`fill_struct_decl`/`fill_enum_decl` 进出维护 `filling_types`。
- `ensure_nominal_ready(ty)`：按值遍历目标（Array/Tuple/Volatile/Mmio/Shared/Closure env/Struct fields/Enum variant fields），未填的名义类型用保留的 AST 调用既有 `fill_struct_decl`/`fill_enum_decl` 按需填充；**正在填 → false**；完成后对所有已填完且非正在填的名义类型反复 `refresh_nominal` 到稳定。
- `layout_in_len_value(kind, ty, field, span)`：`lower_type` 定目标 → `ensure_nominal_ready` → `layout_of`/`field_by_name`（`Format` 拒绝；`offset_of` 校验结构体/字段）；失败给清晰原因。
- `infer_len_expr_ty`：`Expr::Layout` → `usize`（`pointer_bits`，无符号）；`eval_len_value`：`Expr::Layout` → `layout_in_len_value` 的值（按期望整数位宽掩码）；`check_len_names` 走既有 `_` 分支（布局内建不引用 const 名；类型里的数组长度由 `lower_type` 自己求值）。
- 既有 R3/R4 的 `const` 名/表达式求值、错误映射（`E-UNSUPPORTED`/`E-TYPE-MISMATCH`）与 `recompute_nominal_layouts`/`detect_value_cycles` 保留；`fill` 标记只在新增按需路径与正常路径共用，不改变已有布局结果。
- 测试：`crates/lanc/tests/layout_in_len.rs`（3 项）：
  1. `layout_builtins_in_array_lengths_and_forward_refs_run`：`Header`(8/4)、`Regs`(16/8；data 偏移 8)、`Fwd`（写在 `After` 前；16/1；data 8、pad 8）、`After`(8/8)、`Frame`（24/4；hdr 0/body 8/tail 16）、`RegBuf`（24；data_at 16）、`ConstBuf`（33/1）、`AlignBuf`（8）、`const REG_BYTES`/`A8`、`ZEROS: [u8; size_of::<Regs>()]`、`static mut SBUF`、数组参数 `take([u8; size_of::<Regs>()])`、局部 `[u8; ...]`（直接/const/offset/align/+1）；`--check`/`--run` 0；
  2. `layout_in_lengths_register_layout_evidence_run`：`#[repr(C)]` `UartRegs`/`RegBlock`、`#[repr(packed)]`、`#[repr(align(16))]`、`RegFile`/`RegFileBuf`/`[RegBlock; 2]` 的 26 个 const 断言（size/align/offset/长度）；`--check`/`--run` 0；
  3. `layout_in_len_boundaries_are_diagnostics`：6 负例（自引用、互相依赖、`offset_of` 非结构体、`offset_of` 未知字段、未知类型、`Format`）。
- 同步改 R8 测试：`layout_builtins.rs` 的 2 个“长度上下文 E-UNSUPPORTED”负例（`array_len_size_of`/`const_len_size_of`）已迁为 R9 正向测试，剩余 9 个边界负例。

## 3. 验证

- 定向（2026-12-19 12:1x）：`cargo test -p lanc --test layout_in_len --test layout_builtins` → **3/3 + 3/3 通过**；`grammar_contract`（加 G-S-35）/`contract`/`l-frontend` 见 precheck。
- precheck（2026-12-19 12:11–12:15，187.3s）：`l-frontend` **66 passed**（含 `grammar_contract` 4/4（G-S-35）、`contract` 6/6）；`checks` 363 passed + 1 ignored + 10 个 const/layout 系（`layout_in_len` 3、`layout_builtins` 3、`const_assert` 3、`const_enum` 3、`const_static` 6、`const_nested_read` 3、`const_len_expr` 3、`const_array_len` 3、`const_eval_ops` 3、`const_eval_float_cast` 3）= **396 passed / 0 failed / 1 ignored**；`clippy -p l-frontend -p l-hir -p l-mir -p lanc --all-targets -- -D warnings` → **0**；合计 **462 passed / 1 ignored**（19 result 行）。
- **官方本地全量门**（2026-12-19 12:16–12:23；main `2cf5b8a` + R9 改动（门启动时修复 AI 275 尚未提交）；默认 target、串行、无并发全量门）：**exit 0 / 1394 passed / 0 failed / 6 ignored / 104 result 行 / 425.8s / `QUALITY GATE PASSED`**；fmt 0、clippy 0、Linux musl check 过；QEMU boot smoke 1 + H1 fuzz 1；**门后孤儿 0**（无 `a.out`/`lanc`/`qemu` 残留；temp `a.out` 0）。
  - **并发窗口如实记录**：门 12:16 启动；修复 AI 275 在 12:20 提交 `060b2d6`（`-g` 调试类型：闭包/`&dyn Trait`/`&dyn Fn`/指向胖引用；`emit.rs` debug 发射；`dap 44→45`，+1；`bin` 仍 61）。门内**晚编译**的 `dap` 测试为 **45**（编入 275 的 +1）且带其 `emit.rs` debug 改动；`bin` 61 无变化 → **门树 = `060b2d6` + R9 `74c5935` = 最终树**；**1394 = 1390 + R9 3 + 275 1**（R8 1390 = 1387 + 274 3）。
- **CI**：R8 CI `50441624129`（核对/回填）；274 CI `50441258349` **success**；275 CI 推送后触发（待核对）；R9 推送后触发（HEAD 为本轮状态提交；写稿时 pending；R10 核对回填）。
- **孤儿清理/提交**：**门后孤儿 0**（清理前后候选：仅 DSH 自身进程；未杀任何测试进程；temp `a.out` 0）；提交 **`74c5935`**（feature/docs：`resolve.rs` + 新 `layout_in_len.rs` + `layout_builtins.rs`（2 旧负例迁正）+ 样本 G-S-35 + 05/06/08/17/22/三环镜像 + P-25 + 手册）；状态提交（本证据/台账/21/交接/HANDOFF/manifest + hash 回填）见 `git log`（在修复 AI 275 `060b2d6` 之上）。

## 4. 下一步（R10 主线继续）

- **R10**：GL-11a 剩余收口——位域（字段级位宽）无设计细则（05/06/12/D88 只列为能力，未定语法/布局/读写语义）；先核对设计定最小可用形态（或做 `const` 泛型/寄存器布局的剩余收口）；R11 `const fn`/fuel；R12 GL-11a 收口审计（GAP-28 逐项对照）；再 P0 GAP-03/07/25 → GL-11b/c/d → GL-11f–k → GL-08/09/10/手册/契约。
- 边界：Gate-L 未过、无发布；GAP-28 🟡；P0 GAP-03/07/25；诊断码 100。
- 证据/台账：本文件、`docs/l9.5/mainline-40-rounds-2026-12-19.md`、21 §259；`HANDOFF.md`、`status/manifest.json`、`KNOWN_PITFALLS.md` P-25。
