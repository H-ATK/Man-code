# GL-04f / GAP-19（语法人体工程学）：元组结构体 `struct Pair(T1, T2)`——按位置字段名 `"0"`/`"1"`…、`Pair(a, b)` 构造、`p.0`/`p.1` 读写/借用/`&`·`&mut`·`Box` 自动解引用/嵌套 `w.0.1`/`self.0`、`let (a, b) = p` 按位置解构；文法 68 规则（`StructItem` 扩展）+ 样本 88 + D-G-15；`tuple_struct.rs` 新 2；测试 1663→1665

> 台账：**B2** `docs/l9.5/mainline-40-rounds-2026-12-20-b2.md` R8（用户 2026-12-20 约 21:5x：清除旧批次待发送自动目标、重开 40 轮 B2 R1–R40、每轮结束自动下一轮）；起点 HEAD `8781a14`（B2-R7 收口）。
> 性质：**语法/前端 + checker 轮**（`l-frontend` parser/dump、`l-hir` check、`docs/spec`；lower/MIR/borrow **零改动**）→ 按 D91 本地 **precheck + 全量门 + 完整 conformance**。
> 诊断码仍 **102**（零新码；复用 `E-PARSE-TOKEN`/`E-FIELD-UNKNOWN`/`E-CALL-ARITY`/`E-TYPE-MISMATCH`/`E-MOVE-OUT-OF-REF`）；内建名仍 **32 行**；**测试 1663 → 1665（+2：`tuple_struct.rs` 新 2）**；文法 **68 规则不变**（`StructItem` 扩展）、样本 **85 → 88**、判定 **D-G-15**。

## 1. 背景（B2-R8 前）

R5/R6 落地元组字面量/字段/嵌套与解构 `let (a, b) = e`，但**元组结构体** `struct Pair(i64, i64)` 仍 `E-PARSE-TOKEN`（`parse_struct` 只认 `{`）；`Pair(1,2)` / `p.0` 无从谈起；`struct T1(u8, u8)` 在 05 §3.3 表中标 ⛔。GL-04f 余项「元组结构体」。

## 2. 设计（B2-R8）——**零新 AST/HIR/MIR 节点/形状**

- **parser**（`parse_struct`）：`struct Ident [TypeParams]` 后，若遇 `(` → 解析 `( Type { "," Type } [ "," ] )`（≥1 项、可尾逗号），把位置字段记为 `FieldDecl { name: "0"/"1"…, ty }`；`struct S()` 零字段 → `E-PARSE-TOKEN`「元组结构体至少需要 1 个字段（`struct S(T1, T2)`）」；缺 `)` → 既有 `E-PARSE-TOKEN`。命名结构体 `{ ... }` 分支不变。
- **dump**（`Item::Struct`）：字段名恰为 `"0".."n-1"` 时按位置渲染 `struct Pair(i64, i64)`，否则原样 `struct X { ... }`。
- **后续全走既有结构体路径**（因此无新逻辑/新形状）：
  - 构造 `Pair(a, b)` → `HirCallee::Struct(ty)`：元数 `E-CALL-ARITY`「结构体构造需要 2 个字段，这里给了 3 个」；字段类型 `E-TYPE-MISMATCH`「字段 `1` 需要 `i64`，却得到 `bool`」（字段名显示数字串）。
  - 字段 `p.0`/`p.1`：checker `field_by_name`（Struct 字段名 "0"）；lower `field_by_name`/`field_offset`；`&`/`&mut`/`Box` 自动解引用（R5 前既有）；嵌套 `w.0.1`；`self.0` 方法；赋值/借用/`&mut` 写；字段级 move / 覆盖 / `emit_field_drops`（段名 "0"/"1"）；数组/`Vec<Pair>`（Copy）；布局/字段偏移。
  - 越界 `.2` → `E-FIELD-UNKNOWN`「这个结构体没有字段 `2`」；命名结构体 `.0` 仍「这个结构体没有字段 `0`」（不误当元组/元组结构体）。
- **按位置解构**（`let (a, b) = p`）：R6 的 resolve 去糖（`__man_tup$<id>_<arity>` 临时 + 逐字段 `let`）不变；checker 元数校验新增 **`tuple_like_items(types, t)`**：`Tuple`、**元组结构体**（字段名恰为 `"0".."n-1"` 的 Struct）、或一层 `&`/`Box` 包裹 → 字段类型列表；命名结构体/其他 → None。
  - 元数不符：`E-TYPE-MISMATCH`「元组模式有 2 项，却匹配 `Triple`（3 项）」（`display_type` 给名字）；非元组/命名结构体：`E-TYPE-MISMATCH`「元组模式（2 项）需要元组值/元组结构体（或 `&`/`Box` 元组），却得到 `Named`」。
  - `let (a, b) = &p`（Copy 字段）合法；owned 字段经 `&` 移出 → `E-MOVE-OUT-OF-REF`；`let (a, b) = p` 整根 move p → p 不可再用。
- **文法/文档**：`StructItem = "struct" Ident [ TypeParams ] ( "{" { NL } { FieldDecl } "}" | "(" Type { "," Type } [ "," ] ")" ) ;`（无新规则 → 68）；`05-语法完整文法.md` §3.3 表/示例、§4.1 G-ITEM-04、§4.2 语法清单、§4.7.2 `FieldDecl` 说明更新；§4.1.1 嵌入块由 EBNF 重生成逐字一致；样本 +3（G-S-86 接受 `struct Pair(i64, i64)`、G-S-87 接受尾逗号 `struct Owned(String, i64,)`、G-S-88 拒绝缺 `)`）→ **88**；判定 +**D-G-15**（去糖为位置字段/复用结构体路径/零字段拒绝/模式不支持/`offset_of` 限制）。

## 3. 行为（已验证，`tuple_struct.rs` + 探针）
| 形态 | 结果 |
|---|---|
| `struct Pair(i64, i64)`；`Pair(1i64, 2i64)`；`p.0`/`p.1` 读写；`q.1 = 4` | run 0 |
| `fn mk() Pair`；`fn bump(p: &mut Pair) { p.0 = 10 }`；`fn read(p: &Pair)`；`impl Pair { fn sum(&self) { self.0 + self.1 } }` | run 0 |
| 嵌套 `struct Wrap(Pair, i64)`：`w.0.1`、`m.0.0 = 9`、`let (mp, mk2) = &m` | run 0 |
| `let (a, b) = q`（整根 move 后 q 不可再用）；`let (c, d) = &p`；`let (pa, pb) = Pair(1, 2)` | run 0 |
| 数组 `[Pair; 2]`、`Vec<Pair>`（Copy 元素 push/下标 + `unsafe { vec_free }`） | run 0 |
| owned `struct Owned(String, i64)`：`let s: String = t.0`、`t.1 = 5`、`t.0 = new`；嵌套 `struct S(Owned, i64)`：`let x: String = s2.0.0`、`s2.0.0 = new`、`let (y, k) = s2`；`let (_, z) = (string_from("cc"), 9)` | run 0；MIR `drop(_` ≥4 |
| `p.2` | `E-FIELD-UNKNOWN`「这个结构体没有字段 `2`」 |
| `Pair(1, 2, 3)` | `E-CALL-ARITY`「结构体构造需要 2 个字段，这里给了 3 个」 |
| `Pair(1i64, true)` | `E-TYPE-MISMATCH`「字段 `1` 需要 `i64`，却得到 `bool`」 |
| `let (a, b) = Triple(1, 2, 3)` | `E-TYPE-MISMATCH`「元组模式有 2 项，却匹配 `Triple`（3 项）」 |
| `let (a, b) = named_struct` | `E-TYPE-MISMATCH`「元组模式（2 项）需要元组值/元组结构体（或 `&`/`Box` 元组），却得到 `Named`」 |
| 命名结构体 `n.0` | `E-FIELD-UNKNOWN`「这个结构体没有字段 `0`」 |
| `struct Empty()` | `E-PARSE-TOKEN`「元组结构体至少需要 1 个字段（`struct S(T1, T2)`）」 |
| `struct Pair(i64, i64`（缺 `)`） | `E-PARSE-TOKEN`「这里需要 `)`，却看到换行」 |

## 4. 测试（`crates/lanc/tests/tuple_struct.rs` 新 2；测试 1663 → 1665）
- **`tuple_structs_construct_fields_refs_and_destructure_run`**（正例 run 0 + `--emit-mir`/`--emit-ir`）：构造/字段/`&`·`&mut` 自动解引用/`self.0`/嵌套/数组/`Vec<Pair>`（Copy）/按位置解构（含 `&` 与嵌套 `&m`）。
- **`tuple_struct_owned_fields_move_reinit_and_diagnostics`**（run 0 + MIR `drop(_`≥4 + 8 负例）：owned 字段 move/覆盖、嵌套字段路径 `s2.0.0`、`let (y, k) = s2`、`(_, z)` 丢弃；负例：越界/构造元数/构造类型/元组模式元数/命名结构体解构/命名结构体 `.0`/零字段/缺 `)`。
- **`grammar_contract` 5**（`l-frontend`）：68/68 规则覆盖、样本 **88**、D-G-13/14/15、05 逐字同步、parse/reject。
- 回归：`checks` 383/1 ignored、`tuple_syntax` 3、`real_bench` 5、`init_flow` 6、`enum_drop` 3、`box_heap` 5、`box_field_move` 2、`field_moves` 3、`hashmap` 5、`target32_heap` 2、`target32_layout` 3、`user_addr_limit_32` 3、`cli` 64、`fmt` 7、`test_cmd` 26、`dap` 107、`nll` 2 全过；`l-frontend`/`l-types`/`l-hir`/`l-mir`/`l-borrow`/`l-codegen-llvm` 全过。
- `evidence-counts -Update`：bins **126**、tests **1669**、ignored 6、cargo-passed **1663**、门预期 **1665** = manifest ✓。

## 5. precheck、门、提交（回填）
- 测试数：1663 → **1665**（+2）；诊断码 **102**；内建名 **32 行**；文法 68 规则（样本 88）。
- precheck（2026-12-21 01:53:40–01:57:53，≈252.9s；开跑 HEAD `8781a14`（B2-R7 收口；修复 AI 窗口 423–462 已收尾；D91 门中只读/待命）+R8）：musl 0、crates 0、lanc 定向 0、**clippy 0**、fmt 0、evidence-counts 0 → **60 行 / 967 passed / 0 failed / 1 ignored**（`tuple_struct` 2、`tuple_syntax` 3、`grammar_contract` 5、`checks` 383/1 ignored、`real_bench` 5、`init_flow` 6、`enum_drop` 3、`box_heap` 5、`box_field_move` 2、`field_moves` 3、`hashmap` 5、`target32_heap` 2、`target32_layout` 3、`user_addr_limit_32` 3、`cli` 64、`fmt` 7、`test_cmd` 26、`dap` 107、`nll` 2、`l-frontend`（含 grammar_contract 5）/`l-types`/`l-hir`/`l-mir`/`l-borrow`/`l-codegen-llvm` 等；未含 conformance 15）。
- **官方门尝试 1 通过（2026-12-21 01:57:53–02:08:04，≈610.8s；开跑 HEAD `8781a14`（B2-R7 收口；树含 R8 未提交改动；D91 门中修复 AI 只读/待命 → 窗内无提交）**：**exit 0 / 1665 passed / 0 failed / 6 ignored / 143 行 / 610.8s / `QUALITY GATE PASSED` / 门后孤儿 0**；fmt 0、clippy 0、Linux musl 过；QEMU boot smoke + H1 fuzz；**`checks` 383/1 ignored、`conformance` 15（完整）、`tuple_struct` 2、`tuple_syntax` 3、`grammar_contract` 5、`real_bench` 5、`init_flow` 6、`cli` 64、`dap` 107 等；`evidence counts` 步骤门内执行 → `EVIDENCE COUNTS OK`**。**P-51**：窗内无提交（`8781a14..HEAD` 空；修复 AI 窗口 423–462 已收尾待命）→ 无需 P-51 复跑（门即稳定树）→ **最终 1665 = 门 1665 + 0**（R7 1663 + `tuple_struct` +2）。**D91 实测**：precheck 1 次 + 门 1 次；无门重试/无并发 flake；门 610.8s；一次通过；conformance 完整。
- **P-51**：窗内无提交 → 无需 P-51 复跑（门即稳定树；R8 改动在门快照工作树内）；见上。
- 最终：**1665 = 门 1665 + 0**；**提交**：**`f7b0dbd`**（`l-frontend/src/{parser,dump}.rs`、`l-hir/src/check.rs`、`tuple_struct.rs` 新 2、`evidence-counts.json`、`docs/spec` 文法/样本 88/D-G-15、05、R8 证据、P-87、21 §320、22 GAP-19、17 GL-04f、三环 + 状态提交）；CI：R22 `44a02eb` ci+release success；B2 admin `f0cec6c` ci success；R1 `ab6fbe3` ci success；R2 `3ae47f2` ci+release success；R3 `e8890a5` ci+release success；R4 `4b95fa6` ci+release success；R5 `5789171` ci+release success、`a7a1a1b` failed（漏文件树）、`ba9f6d1` ci success；R6 `30c05ef` ci+release success（`4c507d9` 无 runs）；R7 `8781a14` ci+release success（`c625871` 无 runs）；**R8 `f7b0dbd` 推送后 pending（B2-R9 回填）**；**门后孤儿 0**。

## 6. 边界（如实）与后续
- **不支持**：元组结构体模式 `S(a, b)` 与结构体模式 `match`（match 仍只认枚举/字面量；`let S(a, b) = ...` 不支持）；`offset_of(S, 0)` 数字字段名（第二参是 Ident；边界）；零字段 `struct S()`（`E-PARSE-TOKEN`）；泛型元组结构体语义（用户泛型仍 `E-UNSUPPORTED`，GL-04b）；`#[repr(C)]` 元组结构体未专门测（路径共用，预期可用）；`Box<Pair>` 字段自动解引用未专门测（路径共用）；常量 `const P: Pair = Pair(1, 2)` 未测（常量求值路径共用）。
- **位置字段名即 `"0"`/`"1"`**：`--dump` 对命名结构体若字段名恰为 `"0"` 会被当作元组结构体渲染（用户无法写出数字字段名，无冲突）；诊断中字段名显示数字串（如「字段 `1` 需要 `i64`」）。
- **元组结构体与真元组**：同名 `.0` 字段访问/解构行为一致；但类型仍名义结构体（`Pair` ≠ `(i64,i64)`；`let p: Pair = (1, 2)` 类型不匹配；`Pair` 可带方法与 `impl`，真元组无；`1 元组结构体 struct One(i64)` 可用，而真 1 元组仍不支持）。
- 仍缺（D90 全部 1.0 必做）：GL-04f 其余（`if let`/`while let`/`let ... else`、`for (a,b)`、元组模式/结构体模式 `match`、单元素真元组、模式糖、`fmt` 折行细化）；GAP-03 字段级运行时 drop 标志/FnMut/FnOnce/动态下标元素移出/`*r` 引用 T/自定义迭代器/OQ-U-07/08/09/线程锁 SMP；GAP-07 `validate`/EFAULT/页表/CR3/32 位 hosted-内核堆/`cap_revoke_all(domain)`/TOCTOU/DMA；GAP-25 H3 连续夜间/Linux 宿主原生全量/多机 RSS/parser 形式等价/liveness worklist；GL-11c 余项；GL-11a/b/d/f–k；GL-08/09/10；手册/dogfood/契约；COMMON-01。
- **GAP-19/GL-04f 仍 🟡；GAP-03/07/25/30 仍 🟡；Gate-L 未过、无发布**；诊断码 **102**；测试 **1665**。
