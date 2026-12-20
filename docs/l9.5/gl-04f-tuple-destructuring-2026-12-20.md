# GL-04f / GAP-19（语法人体工程学）：元组解构 `let (a, b) = e`——≥2 项、元素 ident/`_`/`mut`/嵌套、`let (a,b): (T,U)`、`let mut (a,b)`；resolve 去糖合成临时 + 逐字段 `let`；checker 模式元数校验；`_` 字段随临时作用域末析构；文法 68 规则 + 样本 85 + D-G-14；`tuple_syntax.rs` 2→3；测试 1661→1662

> 台账：**B2** `docs/l9.5/mainline-40-rounds-2026-12-20-b2.md` R6（用户 2026-12-20 约 21:5x：清除旧批次待发送自动目标、重开 40 轮 B2 R1–R40、每轮结束自动下一轮）；起点 HEAD `ba9f6d1`（B2-R5 补正回填；代码 `fb09ec8`+fixup `5789171`）。
> 性质：**语法/前端 + resolve + checker 轮**（`l-frontend` ast/parser/dump、`l-hir` resolve/check、`l-mir` 不变、`docs/spec`）→ 按 D91 本地 **precheck + 全量门 + 完整 conformance**。
> 诊断码仍 **102**（零新码；复用 `E-TYPE-MISMATCH`/`E-PARSE-TOKEN`/`E-RESOLVE-DUPLICATE`/`E-MOVE-OUT-OF-REF`/`E-USE-AFTER-MOVE`）；内建名仍 **32 行**；**测试 1661 → 1662（+1：`tuple_syntax.rs` 2→3）**；文法 **66 → 68 规则**（`LetPat` 扩展 + `TuplePat`/`TupleElem`）、样本 **81 → 85**、判定 **D-G-14**。

## 1. 背景（B2-R6 前）

R5 落地元组**字面量/字段/类型**，但 `let (a, b) = t` 仍 `E-PARSE-TOKEN`（`let` 后只接受 Ident/`_`）；GL-04f 余项「元组解构」。
R6 目标：`let (a, b) = e`（≥2 项）、元素变量/`_`/`mut`/嵌套元组模式、`let (a,b): (T,U) = e`、`let mut (a,b)`；模式元数必须与元组元数一致；owned 字段 move、剩余/`_` 字段随临时析构；不引入新 HIR/MIR 语句形状（去糖）。

## 2. 设计（B2-R6）

### 2.1 语法（`ast.rs`/`parser.rs`/`dump.rs`）
- `ast::Pat` 增 `Tuple { elems: Vec<Pat>, span }`；`parser` 的 `Let` 分支：`let [mut]` 后若遇 `(` → `parse_tuple_pat(outer_mut)`。
- `parse_tuple_pat`：`( elem , elem { , elem } [ , ] )`；元素 = `[mut]` 变量 / `_` / 嵌套 `TuplePat`（`mut` 只能加在变量名前；嵌套前 `mut` → 诊断）；`let mut (a,b)` 的 `outer_mut` 使所有绑定可变；**≥2 项**（`(a,)` → `E-PARSE-TOKEN`「元组模式至少需要 2 项（`(a, b)`）；单值请直接写 `let a`」）。
- `dump.rs::pat_name` 渲染 `(a, b)`。
- 文法：`LetPat = Ident | TuplePat ;`（原 `Ident`；`_` 是 Ident token，故机器可读文法不需另列）；新增 `TuplePat = "(" TupleElem "," TupleElem { "," TupleElem } [ "," ] ")" ;`、`TupleElem = [ "mut" ] Ident | TuplePat ;` → **68 规则**；`05-语法完整文法.md` §4.1/§4.2/§4.1.1 同步（嵌入块由 EBNF 重生成、逐字一致）；样本 +4（G-S-82 TuplePat 接受、G-S-83 TupleElem 嵌套/`_`、G-S-84 TupleElem `mut`、G-S-85 TuplePat 拒绝 `(a,)`）→ **85**；判定 +**D-G-14**（去糖/合成临时名/`_` 时机/元数校验）。

### 2.2 resolve 去糖（`l-hir/src/resolve.rs`）
- `resolve_block` 拦截 `Stmt::Let { pat: Pat::Tuple {..}, .. }` → `resolve_tuple_let`（返回多条 `HirStmt` 追加；`resolve_stmt` 保持单语句，`Pat::Tuple` 分支仅作穷尽占位）。
- 展开：`let __man_tup$<id>_<arity> [ : (T,U) ] = e` + 逐元素 `let name = __man_tup$..i`；嵌套：`let __man_tup$<id>_<arity> = __man_tup$..i` + 递归 `let k = 子临时.j`。
  - 临时名含 `$`（用户标识符写不出 → 无冲突）；不以 `_`/`<` 开头（→ **自动 drop**、不被 `should_auto_drop` 的编译器临时豁免吞掉）；不 push `declared`（不报未使用）。
  - 绑定顺序 = 模式顺序 → 释放逆序（绑定先析构、临时后）；临时字段被绑定 `let a = temp.0` **move** 后，剩余字段（`_` 元素/未绑定）在临时作用域末析构。
  - 类型标注挂在临时上（`let temp: (T,U) = e` → checker 正常校验初值）；绑定类型由字段读推断。
  - `let (a, b)` 无初始值：`E-PARSE-TOKEN`「元组解构 `let (a, b) = ...` 需要初始值 `= 表达式`」（仍照常展开，后续可能伴随未初始化读诊断）。
  - 重复绑定/同作用域遮蔽：`declare` 报 `E-RESOLVE-DUPLICATE`（与 `let a; let a` 一致；Man 不支持同作用域遮蔽）。
  - `_` 元素：不绑定；字段留在临时里到**作用域末**析构（不是立即析构）——见边界。
  - 引用/Box 元组：`let (a, b) = &t` 临时类型 `&(T,U)`；字段读经 R5 的 `&`/`Box` 元组自动解引用一层；Copy 元素合法；owned 元素在字段读处 `E-MOVE-OUT-OF-REF`。

### 2.3 checker 元数校验（`l-hir/src/check.rs`）
- 合成临时名编码元数：`__man_tup$<id>_<arity>`；`check_stmt` 的 `HirStmt::Let` 在推断初值后，对 `__man_tup$` 前缀的局部：剥离一层 `&`/`Box` 后取元组项：
  - 元数不等 → `E-TYPE-MISMATCH`「元组模式有 {arity} 项，却匹配 `（T1, T2, T3）`（3 项）」（嵌套模式在子临时上同样校验）；
  - 非元组 → `E-TYPE-MISMATCH`「元组模式（{arity} 项）需要元组值（或 `&`/`Box` 元组），却得到 `i64`」。
- 字段读/赋值/借用/move/drop 全部走 R5 既有 `Field` 元组路径（`lower.rs` 本轮**零改动**）；HIR/MIR 无新形状。

## 3. 行为（已验证，`tuple_syntax.rs` 第 3 测试 + 探针）
| 形态 | 结果 |
|---|---|
| `let (a, b) = (1i64, 2i64)`；`let (mut x, y) = ...; x = 5`；`let mut (p, q) = ...; p = 9`；`let (_, z) = ...` | run 0 |
| `let (c, d): (i64, i64) = (3i64, 4i64)` | run 0（初值校验挂临时） |
| 嵌套 `let ((a, b), c) = ((1i64,2i64), 3i64)`；`let (d, (e, f)) = (4i64, (5i64,6i64))` | run 0 |
| owned：`let t: (String, String) = ...; let (s1, s2) = t`（t 整根 move，s1/s2 接管） | run 0 |
| `let (s3, n) = pair()`（返回 owned 元组）；`let (_, k) = (string_from("cc"), 7i64)`（`_` String 随临时析构） | run 0 |
| `struct S { p: (String, i64) }`：`let (xs, xk) = s.p`（字段级 move 后解构） | run 0 |
| `let (a, b) = (1i64, 2i64, 3i64)` / 嵌套元数不符 | `E-TYPE-MISMATCH`「元组模式有 2 项，却匹配 `(i64, i64, i64)`（3 项）」 |
| `let (a, b) = 5i64` | `E-TYPE-MISMATCH`「元组模式（2 项）需要元组值（或 `&`/`Box` 元组），却得到 `i64`」（字段读可能再补「这个类型没有字段」噪声） |
| `let (a,) = ...` | `E-PARSE-TOKEN`「元组模式至少需要 2 项」 |
| `let (a, a) = ...`；`let a = 1; let (a, b) = ...` | `E-RESOLVE-DUPLICATE`「同一个作用域里重复定义 `a`」 |
| `let (a, b)`（无初始值） | `E-PARSE-TOKEN`「需要初始值 `= 表达式`」 |
| `let (s, n) = &t`（owned 字段） | `E-MOVE-OUT-OF-REF`（诊断根名显示合成临时 `__man_tup$N`） |
| `let (s, n) = t; t.0` | `E-USE-AFTER-MOVE`「`t` 已 move/drop，不能再用」 |
| `let (a, b) = (1i64, 2i64)` R5 旧负例 | 已转正（R5 测试相应负例删除并注明） |

## 4. 测试（`crates/lanc/tests/tuple_syntax.rs` 2 → 3；测试 1661 → 1662）
- **新增 `tuple_destructuring_binds_fields_and_drops_rest`**：
  - 正例（run 0）：Copy 解构、`mut` 元素、`let mut (p,q)`、`_`、类型标注、双向嵌套、owned 整根 move、函数返回 owned 元组、`_` 丢弃 owned 字段、结构体元组字段解构；`--emit-mir` 成功且 `drop(_` ≥ 4（owned 字段/`_` 丢弃字段/解构后剩余）。
  - 8 负例：元数不符、非元组、嵌套元数不符、单元素 `(a,)`、重复绑定、无初始值、引用元组移出 owned、解构后原变量不可用。
- R5 测试更新：原「解构不支持」负例删除（转正）；`tuple_owned_fields_move_reinit_and_diagnostics` 现 8 负例。
- **`grammar_contract` 5**（`l-frontend`）：68/68 规则覆盖、样本 85、D-G-13/14、05 逐字同步、parse/reject。
- 回归：`checks` 383/1 ignored、`cli` 64、`fmt` 7、`test_cmd` 26、`real_bench` 4、`init_flow` 6、`enum_drop` 3、`array_init` 2、`partial_init` 2、`replace_drop` 2、`replace_swap` 2、`box_heap` 5、`box_field_move` 2、`field_moves` 3、`for_borrow` 2、`hashmap` 5、`target32_heap` 2、`target32_layout` 3、`user_addr_limit_32` 3、`dap` 107 全过；`l-frontend`/`l-types`/`l-hir`/`l-mir`/`l-borrow`/`l-codegen-llvm` 全过。
- `evidence-counts -Update`：bins **125**、tests **1666**、ignored 6、cargo-passed **1660**、门预期 **1662** = manifest ✓。

## 5. precheck、门、提交（回填）

- 测试数：1661 → **1662**（+1）；诊断码 **102**；内建名 **32 行**；文法 68 规则（样本 85）。
- precheck（2026-12-21 00:12:10–00:17:10，≈299.6s；开跑 HEAD `ba9f6d1`（B2-R5 补正回填；修复 AI 窗口 423–462 已收尾；D91 门中只读/待命）+R6）：musl 0、crates 0、lanc 定向 0、**clippy 0**、fmt 0、evidence-counts 0 → **63 行 / 972 passed / 0 failed / 1 ignored**（`tuple_syntax` 3、`grammar_contract` 5、`checks` 383/1 ignored、`cli` 64、`fmt` 7、`test_cmd` 26、`real_bench` 4、`init_flow` 6、`enum_drop` 3、`array_init` 2、`partial_init` 2、`replace_drop` 2、`replace_swap` 2、`box_heap` 5、`box_field_move` 2、`field_moves` 3、`for_borrow` 2、`hashmap` 5、`target32_heap` 2、`target32_layout` 3、`user_addr_limit_32` 3、`dap` 107、`l-frontend`（含 grammar_contract 5）/`l-types`/`l-hir`/`l-mir`/`l-borrow`/`l-codegen-llvm` 等；未含 conformance 15）。
- **官方门尝试 1 通过（2026-12-21 00:17:10–00:27:50，≈639.3s；开跑 HEAD `ba9f6d1`（B2-R5 补正回填；树含 R6 未提交改动；D91 门中修复 AI 只读/待命 → 窗内无提交）**：**exit 0 / 1662 passed / 0 failed / 6 ignored / 142 行 / 639.3s / `QUALITY GATE PASSED` / 门后孤儿 0**；fmt 0、clippy 0、Linux musl 过；QEMU boot smoke + H1 fuzz；**`checks` 383/1 ignored、`conformance` 15（完整）、`tuple_syntax` 3、`grammar_contract` 5、`init_flow` 6、`cli` 64、`dap` 107、`fmt` 7、`test_cmd` 26、`real_bench` 4、`hashmap` 5、`target32_heap` 2、`target32_layout` 3、`user_addr_limit_32` 3 等；`evidence counts` 步骤门内执行 → `EVIDENCE COUNTS OK`**。**P-51**：窗内无提交（`ba9f6d1..HEAD` 空；修复 AI 窗口 423–462 已收尾待命）→ 无需 P-51 复跑（门即稳定树）→ **最终 1662 = 门 1662 + 0**（R5 1661 + `tuple_syntax` +1）。**D91 实测**：precheck 1 次 + 门 1 次；无门重试/无并发 flake；门 639.3s；一次通过；conformance 完整。
- **P-51**：窗内无提交 → 无需 P-51 复跑（门即稳定树；R6 改动在门快照工作树内）；见上。
- 最终：**1662 = 门 1662 + 0**；**提交**：**`4c507d9`**（`l-frontend/src/{ast,parser,dump}.rs`、`l-hir/src/{resolve,check}.rs`、`tuple_syntax.rs` 2→3、`evidence-counts.json`、`docs/spec` 文法 68/样本 85/D-G-14、05、R6 证据、P-85、21 §318、22 GAP-19、17 GL-04f、三环 + 状态提交）；CI：R22 `44a02eb` ci+release success；B2 admin `f0cec6c` ci success；R1 `ab6fbe3` ci success；R2 `3ae47f2` ci+release success；R3 `e8890a5` ci+release success；R4 `4b95fa6` ci+release success；R5 `5789171`（fixup）ci+release success、`a7a1a1b`（状态提交，树缺 3 文件）ci+release failed、`ba9f6d1` ci success；**R6 `4c507d9` 推送后 pending（B2-R7 回填）**；**门后孤儿 0**。

## 6. 边界（如实）与后续

- **去糖实现**（`__man_tup$<id>_<arity>` 临时 + 逐字段 `let`）：`--dump`/诊断中可能看到合成临时名（如 `let (a,b): (i64,i64) = 3 元组` 的第二条「`__man_tup$0_2` 的初始值…」、引用元组移出的根名）；`fmt` 只动空白（不受影响）。
- **`_` 字段析构时机**：留在临时里到**作用域末**（不是立即）；对 owned 字段是更晚析构（安全，但顺序与 Rust 不同）；不改变可观察值。
- **不支持同作用域遮蔽**：`let a = 1; let (a, b) = ...`、`let (a, a)` → `E-RESOLVE-DUPLICATE`（与 `let a; let a` 一致；Man 现有规则）。
- 单元素 `(a,)`/`(e,)`（无 1 元组）；`let (a,b)` 无 `else`/`let ... else`；**`if let`/`while let`** 仍未做；`for (a, b) in ...` 未做；**元组模式 `match`** 未做；元组结构体 `struct S(u8)` 未做；元组字段部分初始化未做；`Vec<(String,i64)>` 下标仍既有非 Copy Vec 元素边界；元组字段运行时 drop 标志/字段级混合沿用 struct 边界（R4 仅整根；`drop(t.0)` 仍 `E-DROP-REF`）。
- 引用元组解构 Copy 元素（`let (a,b) = &copy_tuple`）实现上可行（字段自动解引用），但**未加入测试**；owned 引用解构按预期 `E-MOVE-OUT-OF-REF`。
- 仍缺（D90 全部 1.0 必做）：GL-04f 其余（`if let`/`while let`/`let ... else`、元组模式 `match`、`for (a,b)`、模式糖、元组结构体、`fmt` 折行细化）；GAP-03 字段级运行时 drop 标志/FnMut/FnOnce/动态下标元素移出/`*r` 引用 T/自定义迭代器/OQ-U-07/08/09/线程锁 SMP；GAP-07 `validate`/EFAULT/页表/CR3/32 位 hosted-内核堆/`cap_revoke_all(domain)`/TOCTOU/DMA；GAP-25 H3/连续夜间/Linux 宿主全量/多机 RSS/parser 形式等价；GL-11c 余项；GL-11a/b/d/f–k；GL-08/09/10；手册/dogfood/契约；COMMON-01。
- **GAP-19/GL-04f 仍 🟡；GAP-03/07/25/30 仍 🟡；Gate-L 未过、无发布**；诊断码 **102**；测试 **1662**。
