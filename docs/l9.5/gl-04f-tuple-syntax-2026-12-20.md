# GL-04f / GAP-19（语法人体工程学）：元组源语法第一刀——元组字面量 `(a, b)`、字段 `t.0`/`t.1`（含嵌套 `n.0.1`/`n.0.10`）、类型/参数/返回/结构体字段/数组/Vec、`&`/`&mut`/`Box` 元组自动解引用、owned 字段 move/覆盖；文法 66 规则 + 样本 81 + D-G-13；`tuple_syntax.rs` 新 2 测试

> 台账：**B2** `docs/l9.5/mainline-40-rounds-2026-12-20-b2.md` R5（用户 2026-12-20 约 21:5x：清除旧批次待发送自动目标、重开 40 轮 B2 R1–R40、每轮结束自动下一轮）；起点 HEAD `4b95fa6`（B2-R4 收口）。
> 性质：**语法/前端 + lower 轮**（`l-frontend` lexer/parser/ast/dump、`l-hir` check、`l-mir` lower）→ 按 D91 本地 **precheck + 全量门 + 完整 conformance**。
> 诊断码仍 **102**（零新码；元组字段复用 `E-FIELD-UNKNOWN`/`E-TYPE-MISMATCH`/`E-PARSE-TOKEN`）；内建名仍 **32 行**；**测试 1659 → 1661（+2：`tuple_syntax.rs` 新 2）**；`docs/spec` 文法 **65 → 66 规则**（`TupleExpr`）、样本 **77 → 81**、判定 **D-G-13**。

## 1. 背景（B2-R5 前）

元组**类型**早已存在：`Type::Tuple`、布局/`field_offset(tuple, idx)`、Box/Shared 元素允许元组、`needs_drop`/drop glue 覆盖元组（GL-04a）。但**源语法缺失**（R21/此前记录在 GL-04f 余项）：
- `let t: (i64, i64) = (1i64, 2i64)` → `E-PARSE-TOKEN`（`(` 后只按括号表达式解析）；
- `t.0` → `E-PARSE-TOKEN`（`Dot` 后 `ident()` 遇 `Int` 失败）；
- `let (a, b) = t` → `E-PARSE-TOKEN`（`let` 后只接受 Ident/`_`）；
- 类型 `(T, U)`（参数/返回/结构体字段/数组元素）可解析可用；`struct S(u8)` 元组结构体仍不支持（GL-04f 余项）。

## 2. 设计（B2-R5）

### 2.1 词法：`.` 后数字 = 元组字段下标（不并成浮点）
- 新增 `lexer.rs::prev_is_dot`：上一个已发出 token 是 `Dot` 时，数字扫描**不走浮点分支**、只吃整数位 → `t.0.1` 切成 `t` `.` `0` `.` `1`；`t.0.10` 切成字段 `0` 再字段 `10`（若按浮点会成 `0.1` 丢一位）。
- 非 `.` 后的 `1.5` 仍是浮点；范围 `0..3` 不受影响（`.` 后是 `.` 非数字）。记录为判定 **D-G-13**。

### 2.2 语法（`ast.rs`/`parser.rs`/`dump.rs`）
- **元组字面量**：`(` 后解析首 expr；遇 `,` → 收集 `Expr::Tuple { elems }`（≥2 项；允许尾逗号；`(e)` 仍 `Expr::Paren`）。`(e,)`（仅 1 项）→ `E-PARSE-TOKEN`「元组字面量至少需要 2 项（`(a, b)`）；单值请用括号 `(a)`」（类型 `(T,)` 目前仍按括号类型退化为 `T`，故不做 1 元组）。
- **字段访问**：postfix `.` 后接受 `INT`（`Field{name: "0"/"1"/"10"}`）或 Ident；数字字段不进入 `recv.method(...)` 方法调用分支；`.0.1` 链式两次 Field。
- `dump.rs` 增补 `Expr::Tuple` 渲染（`(a, b)`）。
- 文法：`Postfix` 的 `"." Ident` → `"." ( Ident | INT )`；`Primary` 增 `TupleExpr`；新规则 `TupleExpr = "(" Expr "," Expr { "," Expr } [ "," ] ")" ;` → **66 规则**；`05-语法完整文法.md` §4.1/§4.2/§4.1.1 同步（嵌入块由脚本从 EBNF 重生成、逐字一致）；样本 +4（G-S-78..81：TupleExpr 接受/尾逗号/拒绝 `(e,)`、Postfix 嵌套 `x.0.1`）；判定 +D-G-13。

### 2.3 类型检查（`check.rs`）
- `HirExprKind::Tuple { elems }`：期望类型是元组时按位置传期望（并 `expect(actual, want, "元组元素")`）；否则各自推断；类型 = `tuple(elem_tys)`；最后 `expect(tup, expected, "元组")`（元数不符 → `E-TYPE-MISMATCH`「元组需要 `(i64, i64)`，却得到 `(i64, i64, i64)`」）。
- `Field` 的元组分支：直接元组、`&T`/`&mut T` 元组（自动解引用一层）、`Box<T>` 元组（自动解引用一层）→ `tuple_field_access`：`name.parse::<usize>()` 取第 i 项；非数字/越界 → `E-FIELD-UNKNOWN`「元组没有字段 `2`（元组字段用 `.0`/`.1`… 数字下标；共 2 项）」。结构体/`Box<结构体>` 的 `.0` 仍走原 `E-FIELD-UNKNOWN`「这个结构体没有字段 `0`」（不误当元组）。

### 2.4 降级（`lower.rs`）
- **字面量**：`HirExprKind::Tuple` → 逐元素 `lower_operand` → `self.aggregate(ty, operands)`（与结构体构造同一 `Rvalue::Aggregate`；`aggregate` 统一对 owned 操作数 `mark_operand_moved` → 元素移动/剩余字段析构沿既有 move 机制）。codegen `emit Rvalue::Aggregate` 泛型按 `types.field_offset(agg_ty, i)` 写字段（元组已支持），**无新 MIR/IR 形状**。
- **字段读**（`lower_expr` Field）：在切片 `.len` 特例之后、结构体分支之前：识别元组（direct / `Ref` / `Box`，必要时补 `Deref` 投影）→ `Projection::Field { name: 数字字符串, ty, offset: field_offset(tuple_ty, idx) }` → `uninit_read_ok` → `Rvalue::Use(place)`。
- **字段写/地点**（`lower_place` Field）：同识别；构造 `Field` 投影；`t.0 = v` / `&mut t.0` / `s.p.0 = v` 走既有赋值/借用路径。
- **剩余字段析构**：`emit_field_drops` 增 `TyData::Tuple` 分支：逆序每个未移走元素，段名 = 下标字符串（`"0"`/`"1"`…），`offset = field_offset`，嵌套按 `sub` 递归；整根已移走/该字段已 move → 跳过。与 R14 字段级 move / `move_key`（`Field{name}` 路径段）复用。
- `move_key` 路径段 = `"0"`/`"10"`；move_check/借用/验证器无需改动（`Field` 投影/`Rvalue::Aggregate` 通用）；drop flag 预扫描把元组字段使用当投影根（`t.0` 属 `Field` → 根 `t` 不入候选，符合「仅整根语义」边界）。

## 3. 行为（已验证，`tuple_syntax.rs` + 探针）
| 形态 | 结果 |
|---|---|
| `let t: (i64, i64) = (1i64, 2i64)`；`t.0`/`t.1` 读写；`u.0 = 9i64` | run 0 |
| 嵌套 `((i64,i64),(i64,i64))`：`n.0.1`/`n.1.0`；11 元组 `big.10`；`((11元组), i64)`：`deep.0.10`（`.0.10` 词法切分） | run 0 |
| 返回 `(i64,i64)` 的函数、元组参数、结构体字段 `S { p: (i64,i64) }`、数组元素 `[(i64,i64);2]`、`Vec<(i64,i64)>`（Copy 元素 push/下标 + `unsafe { vec_free }`） | run 0 |
| `&T` / `&mut T` 元组参数：`read(&t)`、`bump(&mut t)`（`t.0 = 10` 经引用写） | run 0 |
| 尾逗号 `(1i64, 2i64,)` | run 0 |
| owned 元组：`let a: String = t.0`（字段 move）、`t.1 = new`、`t.0 = new`（覆盖旧值先析构）、`struct S { p: (String, i64) }` 字段 move/覆盖 | run 0；MIR `drop(_` ≥4 |
| `t.2` / `t.x` | `E-FIELD-UNKNOWN`（越界/非数字） |
| 元数不符 `(i64,i64) = (1,2,3)`；元素不符 `(1i64, true)` | `E-TYPE-MISMATCH`（「元组需要」/「元组元素需要」） |
| 结构体 `.0` | `E-FIELD-UNKNOWN`「这个结构体没有字段 `0`」 |
| `(1i64,)` | `E-PARSE-TOKEN`「至少需要 2 项」 |
| `let (a, b) = (1i64, 2i64)` | `E-PARSE-TOKEN`「`let` 后面需要变量名」（边界：解构留后续） |
| `fn take(t: &(String, i64)) { let s: String = t.0 }` | `E-MOVE-OUT-OF-REF`（引用元组不能移出 owned 字段） |
| 重复移出 `t.0` 两次 | `E-USE-AFTER-MOVE`「`t` 已 move/drop，不能再用」 |

## 4. 测试（`crates/lanc/tests/tuple_syntax.rs` 新 2；测试 1659 → 1661）
- **`tuple_literals_fields_and_functions_run`**（正例，run 0 + `--emit-mir`/`--emit-ir`）：字面量/字段/嵌套 `.0.1`·`.0.10`/尾逗号/函数返回+参数/结构体字段/数组/Vec(Copy)+`vec_free`/`&`·`&mut` 元组；MIR 含 drop。
- **`tuple_owned_fields_move_reinit_and_diagnostics`**（run 0 + MIR drop≥4 + 9 负例）：owned 字段 move、覆盖旧值、结构体元组字段；越界/非数字/元数/元素类型/结构体数字字段/单元素元组/解构未支持/引用元组移出/重复移出。
- **`grammar_contract` 5**（`l-frontend`）：66/66 规则覆盖、样本 81（77+4）、D-G-13、05 与机器可读逐字同步、样本 parse/reject。
- 回归（本地定向）：`checks` 383/1 ignored、`cli` 64、`fmt` 7、`test_cmd` 26、`real_bench` 4、`init_flow` 6、`enum_drop` 3、`array_init` 2、`partial_init` 2、`replace_drop` 2、`replace_swap` 2、`box_heap` 5、`box_field_move` 2、`field_moves` 3、`for_borrow` 2、`hashmap` 5、`target32_heap` 2、`target32_layout` 3、`user_addr_limit_32` 3、`dap` 107 全过；`l-frontend`/`l-types`/`l-hir`/`l-mir`/`l-borrow`/`l-codegen-llvm` 全过。
- `evidence-counts -Update`：bins **125**、tests **1665**、ignored 6、cargo-passed **1659**、门预期 **1661** = manifest ✓。

## 5. precheck、门、提交（回填）

- 测试数：1659 → **1661**（+2）；诊断码 **102**；内建名 **32 行**；文法 66 规则（样本 81）。
- precheck（2026-12-20 23:43:46–23:48:34，≈288.3s；开跑 HEAD `4b95fa6`（B2-R4 收口；修复 AI 窗口 423–462 已收尾；D91 门中只读/待命）+R5）：musl 0、crates 0、lanc 定向 0、**clippy 0**、fmt 0、evidence-counts 0 → **63 行 / 971 passed / 0 failed / 1 ignored**（`tuple_syntax` 2、`grammar_contract` 5、`checks` 383/1 ignored、`cli` 64、`fmt` 7、`test_cmd` 26、`real_bench` 4、`init_flow` 6、`enum_drop` 3、`array_init` 2、`partial_init` 2、`replace_drop` 2、`replace_swap` 2、`box_heap` 5、`box_field_move` 2、`field_moves` 3、`for_borrow` 2、`hashmap` 5、`target32_heap` 2、`target32_layout` 3、`user_addr_limit_32` 3、`dap` 107、`l-frontend`（含 grammar_contract 5）/`l-types`/`l-hir`/`l-mir`/`l-borrow`/`l-codegen-llvm` 等；未含 conformance 15）。
- **官方门尝试 1 通过（2026-12-20 23:48:34–23:58:48，≈613.8s；开跑 HEAD `4b95fa6`（B2-R4 收口；树含 R5 未提交改动；D91 门中修复 AI 只读/待命 → 窗内无提交）**：**exit 0 / 1661 passed / 0 failed / 6 ignored / 142 行 / 613.8s / `QUALITY GATE PASSED` / 门后孤儿 0**；fmt 0、clippy 0、Linux musl 过；QEMU boot smoke + H1 fuzz；**`checks` 383/1 ignored、`conformance` 15（完整）、`tuple_syntax` 2、`grammar_contract` 5、`init_flow` 6、`cli` 64、`dap` 107、`fmt` 7、`test_cmd` 26、`real_bench` 4、`hashmap` 5、`target32_heap` 2、`target32_layout` 3、`user_addr_limit_32` 3 等；`evidence counts` 步骤门内执行 → `EVIDENCE COUNTS OK`**。**P-51**：窗内无提交（`4b95fa6..HEAD` 空；修复 AI 窗口 423–462 已收尾待命）→ 无需 P-51 复跑（门即稳定树）→ **最终 1661 = 门 1661 + 0**（R4 1659 + `tuple_syntax` +2）。**D91 实测**：precheck 1 次 + 门 1 次；无门重试/无并发 flake；门 613.8s；一次通过；conformance 完整。
- **P-51**：窗内无提交 → 无需 P-51 复跑（门即稳定树；R5 改动在门快照工作树内）；见上。
- 最终：**1661 = 门 1661 + 0**；**提交**：**`fb09ec8`**（`l-frontend/src/{lexer,parser,ast,dump}.rs`、`l-hir/src/check.rs`、`l-mir/src/lower.rs`、`tuple_syntax.rs` 新 2、`evidence-counts.json`、`docs/spec` 文法 66/样本 81/D-G-13、05、R5 证据、P-84、21 §317、22 GAP-19、17 GL-04f、三环 + 状态提交）；CI：R22 `44a02eb` ci+release success；B2 admin `f0cec6c` ci success；R1 `ab6fbe3` ci success；R2 `3ae47f2` ci+release success；R3 `e8890a5` ci+release success；R4 `4b95fa6` ci+release success；**R5 `fb09ec8` 推送后 pending（B2-R6 回填）**；**门后孤儿 0**。 **提交补正（2026-12-21 00:0x）**：`fb09ec8`（R5 代码/测试，18 文件）漏 stage 3 个文件——`crates/l-hir/src/hir.rs`（`HirExprKind::Tuple`）、`crates/l-hir/src/resolve.rs`（`ast::Expr::Tuple → HirExprKind::Tuple`）、`crates/lanc/src/audit.rs`（`walk_expr` Tuple 分支）→ 补交 **`5789171`**（fixup，仅补交、不改代码/测试/证据）；**precheck（23:43:46–23:48:34）与全量门（23:48:34–23:58:48，1661/0/6/142 行）运行的工作树已包含这 3 个未提交改动 → 门/证据针对完整 R5 树有效**；`a7a1a1b` = R5 状态提交；**`5789171` 为当前 HEAD（工作树干净）**。`fb09ec8` 单独不可构建（CI 无 runs）；CI 以 `5789171` 为准。

## 6. 边界（如实）与后续

- **单元素元组** `(e,)`：字面量报错；类型 `(T,)` 仍按括号类型退化为 `T`（与 05 §3.7 表一致）；**无 1 元组**。
- **解构** `let (a, b) = t`、`let (a, b): (T, U) = ...`、`for (a, b) in ...`、**元组模式 `match`** 仍未支持（`E-PARSE-TOKEN`/模式边界）；留 GL-04f 后续。
- **元组字段部分初始化**（`let mut t: (String, i64); t.0 = ...`）未专门测/未承诺（既有字段级初始化跟踪主要针对 struct；整数/整根初始化/覆盖已测）。
- **元组结构体** `struct S(u8)` 仍不支持（`E-PARSE-TOKEN`，GL-04f 余项）。
- `Vec<(String, i64)>` 下标/`v[i]`（非 Copy Vec 元素索引）仍是既有 Vec 边界（`E-UNSUPPORTED`）；`Vec<(i64,i64)>` 等 Copy 元素可用。
- 元组字段上的**运行时 drop 标志/字段级混合路径**沿用 struct 既有边界（R4 仅整根；`drop(t.0)` 仍 `E-DROP-REF`）。
- `Box<(i64,i64)>` 字段自动解引用已实现但**本轮测试未覆盖**（`Box` 元素允许元组；`&`/`&mut` 元组有测试）；`fmt` 未专门测元组排版（`fmt` 7 回归过）。
- 仍缺（D90 全部 1.0 必做）：GL-04f 的 `if let`/`while let`/`let ... else`、模式糖、元组解构、元组结构体、`fmt` 折行细化；GAP-03 字段级运行时 drop 标志/FnMut/FnOnce/动态下标元素移出/`*r` 引用 T/自定义迭代器/OQ-U-07/08/09/线程锁 SMP；GAP-07 `validate`/EFAULT/页表/CR3/32 位 hosted-内核堆/`cap_revoke_all(domain)`/TOCTOU/DMA；GAP-25 H3/连续夜间/Linux 宿主全量/多机 RSS/parser 形式等价；GL-11c 余项；GL-11a/b/d/f–k；GL-08/09/10；手册/dogfood/契约；COMMON-01。
- **GAP-19/GL-04f 仍 🟡；GAP-03/07/25/30 仍 🟡；Gate-L 未过、无发布**；诊断码 **102**；测试 **1661**。
