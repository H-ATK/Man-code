# GL-04f（易用/语法人体工程学）：单元素真元组 `(e,)`/`(T,)`/`(a,)`——字面量/类型/字段 `.0`/函数参数与返回、`let (a,)` 解构（owned/`_`/`mut`）、1 字段元组结构体、数组/Vec `for (a,) in xs`、嵌套 `((a,), b)`、条件 move `t.0` 守卫；`(e)` 仍括号、`(a)` 仍错误；文法样本 91→95 + D-G-17；`tuple_syntax.rs` 5→6；测试 1677→1678；H3 仍过

> 台账：**B2** `docs/l9.5/mainline-40-rounds-2026-12-20-b2.md` R15（用户 2026-12-20 约 21:5x：清除旧批次待发送自动目标、重开 40 轮 B2 R1–R40、每轮结束自动下一轮）；起点 HEAD `e6cc374`（B2-R14 收口）。
> 性质：**GL-04f（易用/语法糖，编译期去糖、零运行时成本）**——GAP-19 余项「单元素真元组 `(e,)`」（R5/R6/R8/R13 文档一直列为边界）；`crates\l-frontend`（parser/dump）+ `l-hir`（display）+ `l-mir`（类型打印）小改；lower/borrow/checker 核心逻辑零改动（复用元组/解构/for-each 机制）→ 按 D91：**precheck + 全量门 + 完整 conformance**。
> 诊断码仍 **102**（零新码；复用 `E-PARSE-TOKEN`/`E-TYPE-MISMATCH`/`E-FIELD-UNKNOWN` 等）；内建名仍 **32 行**；**测试 1677 → 1678（+1：`tuple_syntax.rs` 5→6）**；文法 **69 规则（不含新规则）/ 91→95 样本 / 16→17 决策（D-G-17）**。

## 1. 背景（GL-04f 余项 → R15）

- R5 元组源语法（`(a,b)` ≥2 项；`(e,)` 报 E-PARSE-TOKEN）、R6 `let (a,b)` 解构（≥2 项；`(a,)` 报错）、R8 元组结构体 `struct Pair(T1,T2)`（≥1 字段；`let (a,) = W(1)` 也因模式 ≥2 被拒）、R13 `for (a,b)`。
- 三处显式「≥2」限制：表达式元组字面量（`(e,)` 报错）、模式 `parse_tuple_pat`（`(a,)` 报错）、类型元组 `(T,)` 被当成括号类型 `T`（无法写 1 元组类型）。
- 用户可观察：`struct W(i64)` 无法用 `let (a,) = w` 解构；`for (a,) in xs` 不可写；`Box<(T,)>`/`Vec<(T,)>`/`(T,)` 类型不可表达；`(String,)` 单值元组不可构造。

## 2. 设计（B2-R15）——尾逗号区分单元素元组

- **parser 类型**（`TokenKind::LParen` 类型分支）：跟踪 `trailing`；`(T,)` → `Type::Tuple([T])`；`(T)` → 括号类型 `T`；`()` → `Type::Tuple([])`（unit，既有）。`TupleType` 文法原本已允许 `(T,)`。
- **parser 表达式**（`TokenKind::LParen` 表达式分支）：去掉 `(e,)` 报错；`(e,)` → `Expr::Tuple([e])`；`(e)` → `Expr::Paren`（既有）；`(a, b,)` 尾逗号照旧。
- **parser 模式**（`parse_tuple_pat`）：跟踪 `trailing`；`(a,)`（尾逗号）→ `Pat::Tuple([a])` 合法；`(a)`（无尾逗号）→ 仍 `E-PARSE-TOKEN`「元组模式至少需要 2 项（`(a, b)`）；单元素元组写 `(a,)`；单值请直接写 `let a`」；`(a, b)`/`(a, b,)`/嵌套 `((a,), b)` 照旧。
- **For 目标**：`for (a,) in xs` 合法（`ForBind = TuplePat` 已含单元素）；`for (a) in arr` 由 `parse_tuple_pat` 报错（上方文案）；`for () in arr` → `E-PARSE-TOKEN`「`for` 元组解构至少需要 1 项（`for (a,) in xs` / `for (a, b) in xs`）」（原「至少需要 2 项」随单元素支持调整）；`for (a,) in 0..3` 仍「范围循环…只能绑定单个变量」。
- **dump/类型显示**：`Pat::Tuple`/`Type::Tuple`/`Expr::Tuple` 单元素打印 `(x,)`（空 `()` 仍 `()`）；`check.rs display_type` 与 `l-mir print.rs ty_name` 同步 `(T,)`（诊断/MIR 可读）；`resolve.rs` 对 `Type::Tuple` 既有 lower 路径（空 → unit；非空 → `tuple(lowered)`）不变。
- **复用既有机制（零改动）**：`resolve` 解构去糖 `__man_tup$N_<arity>`（arity=1；`let a = tmp.0`）；checker `tuple_like_items`（1 项元组/1 字段元组结构体/`&`/`Box` 包裹）与元数诊断（「元组模式有 1 项，却匹配…」「元组模式（1 项）需要元组值…」）；layout/drop/`element_copyable`/for-each 元素复制（1 元组 Copy iff 元素 Copy）；R9 元组字段守卫（`t.0` 条件 move：候选 `["0"]` via `field_chain_mir_path` Tuple 分支）；`(String,)` 整值/解构/`_` 落空析构走 Tuple drop 分支。
- **文法**：`TuplePat = "(" TupleElem "," [ TupleElem { "," TupleElem } [ "," ] ] ")"`；`TupleExpr = "(" Expr "," [ Expr { "," Expr } [ "," ] ] ")"`（`TupleType` 不需改）；注释更新；`grammar-samples.json`：G-S-81 `(1i64,)` 由 reject→accept、G-S-85 `let (a,) = t`（`t: (i64,)`）由 reject→accept；新增 G-S-92（`TupleType` `(i64,)` accept）、G-S-93（`TuplePat` `let (a) = t` reject）、G-S-94（`ForEachStmt` `for (a,) in xs` accept）、G-S-95（`ForEachStmt` `for () in xs` reject）→ 样本 **91→95**，规则仍 **69**；`grammar-decisions.json` 增 **D-G-17**（→ 16→17）；05 章 §4.1.1 EBNF 块逐字同步。

## 3. 行为（探针 + 测试；`--run` exit 0 或按诊断）
| 形态 | 结果 |
|---|---|
| `let t: (i64,) = (1i64,)`；`t.0`；`fn id(t: (i64,)) (i64,)`；`a.0` | run 0（7） |
| `let owned: (String,) = (string_from("aa"),)`；`let (s,) = owned`；`let (_,) = wild`（drop 于作用域末） | run 0（owned 移出/`_` 不立即析构） |
| `struct W(i64)`；`let (x,) = W(7i64)` | run 0（1 字段元组结构体解构） |
| `let (mut m,) = (1i64,)`；`m += 2` | run 0（`mut` 元素） |
| 嵌套 `((i64,), i64)` → `let ((na,), nb)`；`((i64,),)` → `let ((ua,),)` | run 0 |
| `[(i64,); 2]` `for (a,) in arr`；`Vec<(i64,)>` `for (a,) in v` | run 0（和 3；R13 for-tuple 去糖复用） |
| `let t: (String,)`；`if c { let x = t.0 }` | 两路 run 0；MIR 字段 flag 守卫（R9 Tuple 分支） |
| `let t: (String,)`；`string_len(t.0)` 后作用域末 | run 0（整 1 元组 drop） |
| `(1i64)` 括号表达式 | 仍为 `i64`（非元组）；run 0 |
| `let (a) = t`（`t: (i64,)`） | `E-PARSE-TOKEN`「元组模式至少需要 2 项（`(a, b)`）；单元素元组写 `(a,)`；单值请直接写 `let a`」 |
| `let (a,) = (i64, i64)` | `E-TYPE-MISMATCH`「元组模式有 1 项，却匹配 `(i64, i64)`（2 项）」 |
| `let (a,) = 5i64` | `E-TYPE-MISMATCH`「元组模式（1 项）需要元组值/元组结构体（或 `&`/`Box` 元组），却得到 `i64`」 |
| `t.1`（`t: (i64,)`） | `E-FIELD-UNKNOWN`「元组没有字段 `1`（…共 1 项）」 |
| `let t: (i64, i64) = (1i64,)` | `E-TYPE-MISMATCH`「元组需要 `(i64, i64)`，却得到 `(i64,)`」（显示 `(i64,)`） |
| `let t: (i64,) = 5i64` | `E-TYPE-MISMATCH`「`t` 的初始值需要 `(i64,)`，却得到 `i64`」 |
| `for (a,) in 0..3` | `E-PARSE-TOKEN`「范围循环…只能绑定单个变量」 |
| `for () in arr` | `E-PARSE-TOKEN`「`for` 元组解构至少需要 1 项（`for (a,) in xs` / `for (a, b) in xs`）」 |
| `for (a) in arr` | `E-PARSE-TOKEN`「元组模式至少需要 2 项…单元素元组写 `(a,)`」（R13 行为保留） |

## 4. 测试与文法合同
- **`tuple_syntax.rs` 5→6**（测试 1677→1678；bins 127）：
  - 新增 **`single_element_tuples_literals_types_fields_and_patterns`**：字面量/类型/`.0`/参数返回、owned `(String,)` 解构、`_`、`mut`、1 字段 `W(i64)`、嵌套 `((na,), nb)`/`((ua,),)`、`(1i64)` 括号、`for (a,)` 数组/Vec、条件 move `t.0`；主函数 12 路断言 + `--run` exit 0；MIR：`(i64,)` 显示、`.0` ≥2、`switch copy _` ≥4；8 负例（`(a)`/元数/非元组/`t.1`/类型元数/显示/for 范围/for 空）。
  - 旧负例 6（`(1i64,)` 字面量拒绝）与旧负例 4（`let (a,)` 拒绝）删除（转正）；R13 `for ()` 断言词改「至少需要 1 项」；文件/测试注释更新（边界移除单元素元组）。
- **文法合同**（`l-frontend --test grammar_contract` 5/5）：规则 **69**（无新增；`TuplePat`/`TupleExpr` 重写）；样本 **95**（G-S-81/85 转 accept + G-S-92..95）；决策 **17**（+D-G-17）；逐规则覆盖/05 同步通过。
- **回归**：`tuple_struct` 2、`for_borrow`、`checks` 383/1 ignored、`box_field_move` 6、`box_heap` 5、`init_flow` 10、`array_init` 2、`array_elem_flags` 2、`field_moves` 3、`move_borrow`、`nll` 2、`enum_drop` 3、`partial_init` 2、`real_bench` 5、`closure_owned_capture` 3、`ref_container_borrow` 2、`hashmap` 5、`target32_*`、`user_addr_limit_32` 3、`cli` 64、`fmt` 7、`test_cmd` 26、`dap` 107 全过；`l-frontend`（含 grammar_contract 5）/`l-types`/`l-hir`/`l-mir`/`l-borrow`/`l-codegen-llvm` 全过。
- `evidence-counts -Update`：bins **127**、tests **1682**、ignored 6、cargo-passed **1676**、门预期 **1678** = manifest ✓。

## 5. 性能/H3（B2-R15 后）
`scripts\stress-h3.ps1 -Scale 1.0`（2026-12-21 08:4x）：10k-fn 2.05s/177.1MB；10k-fields 0.24s/4.7MB；**100k-lines 2.19s/250.8MB**（预算 10s/2048MB）；200-deep 0.24s exit1；many-blocks-4k 0.72s/57.7MB；test 5.50s；**H3 STRESS PASSED**（硬预算下）；R15 只改 parser 单元素元组/dump/类型显示/MIR 打印 + 文法/文档；H3 用例无单元素元组；100k 行 1.96→2.19s（噪声内）；readall 40k 不受影响（R7 边界 ~14.9s）。

## 6. precheck、门、提交（回填）
- 测试数：1677 → **1678**（+1）；诊断码 **102**；内建名 **32 行**；文法 69/95/17。
- precheck（2026-12-21 05:36:08–05:40:51，≈283.2s；开跑 HEAD `e6cc374`（B2-R14 收口；修复 AI 窗口 423–462 已收尾；D91 门中只读/待命）+R15）：musl 0、crates 0、lanc 定向 0、**clippy 0**、fmt 0、evidence-counts 0 → **67 行 / 993 passed / 0 failed / 1 ignored**（`tuple_syntax` 6、`tuple_struct` 2、`for_borrow`、`checks` 383/1 ignored、`box_field_move` 6、`box_heap` 5、`init_flow` 10、`array_init` 2、`array_elem_flags` 2、`field_moves` 3、`move_borrow`、`nll` 2、`enum_drop` 3、`partial_init` 2、`real_bench` 5、`closure_owned_capture` 3、`ref_container_borrow` 2、`hashmap` 5、`target32_heap` 2、`target32_layout` 3、`user_addr_limit_32` 3、`cli` 64、`fmt` 7、`test_cmd` 26、`dap` 107、`l-frontend`（含 `grammar_contract` 5：69 规则/95 样本/17 决策/05 同步）/`l-types`/`l-hir`/`l-mir`/`l-borrow`/`l-codegen-llvm` 等；未含 conformance 15）。
- **官方门尝试 1 通过（2026-12-21 05:40:51–05:51:24，≈633.0s；开跑 HEAD `e6cc374`（B2-R14 收口；树含 R15 未提交改动；D91 门中修复 AI 只读/待命 → 窗内无提交）**：**exit 0 / 1678 passed / 0 failed / 6 ignored / 144 行 / 633.0s / `QUALITY GATE PASSED` / 门后孤儿 0**；fmt 0、clippy 0、Linux musl 过；QEMU boot smoke + H1 fuzz；`tuple_syntax` 6、`tuple_struct` 2、`for_borrow`、`checks` 383/1 ignored、`box_field_move` 6、`box_heap` 5、`init_flow` 10、`array_init` 2、`array_elem_flags` 2、`conformance` 15（完整）、`grammar_contract` 5（69 规则/95 样本/17 决策/05 同步）、`real_bench` 5、`nll` 2、`cli` 64、`dap` 107 等；`evidence counts` 门内 `EVIDENCE COUNTS OK`。**P-51**：窗内无提交（`e6cc374..HEAD` 空）→ 无需 P-51 复跑（门即稳定树）；**最终 1678 = 门 1678 + 0**（R14 1677 + `tuple_syntax` +1）。**D91 实测**：precheck 1 次 + 门 1 次；无门重试/无并发 flake；门 633.0s；一次通过；conformance 完整。
- **P-51**：窗内无提交 → 无需 P-51 复跑（门即稳定树；R15 改动在门快照工作树内）；见上。
- 最终：**1678 = 门 1678 + 0**；**提交**：**`aded00d`**（parser + dump + checker display + MIR print + `tuple_syntax.rs` 5→6 + 文法 EBNF/样本/决策 + 05 同步 + `evidence-counts.json`、R15 证据、P-94、21 §327、22 GAP-19、17 GL-04f、三环 + 状态提交）；CI：R14 `e6cc374` ci+release success（`9202055` 无 runs）；**R15 `aded00d` 推送后 pending（B2-R16 回填）**；**门后孤儿 0**。

## 7. 边界（如实）与后续
- **未做/未测**：元组模式 `match`（`match t { (a, b) => .. }`）仍缺（`if let`/`while let`/`let ... else` 同）；单元素元组模式**必须**尾逗号（`(a)` 仍错误——避免与分组混淆）；`(e,)` 在 `const fn`/全局常量/const 泛型中的单元素元组未单独测；`Box<(T,)>`/`&(T,)` 类型可用但未单独测解构（`let (a,) = &t` 走 R6 `&` 元组一层，应可用，未测）；`offset_of((T,), 0)` 语法无类型字面量（既有边界）；单元素元组与 `Vec`/`HashMap` 泛型参数解析（`Vec<(i64,)>` 已用 ✓）；`(e,)` 与 `for` 元组目标组合已测（`for (a,) in arr/v`）；元组模式 `_` 的析构时机（`let (_,) = (String,)`）与 R6 规则一致（随临时作用域末）；1 元组 `#[repr]`/ABI 与元素同（layout 复用 Tuple 循环）。
- **验证口径**：两路 `--run` 值断言（12 路）+ 8 负例诊断 + MIR 类型显示/字段/守卫 + 文法合同（95 样本/17 决策/05 同步）+ 既有 tuple/for/check 全过；未做形式化 parser 等价证明（GAP-25 仍余）。
- 仍缺（D90 全部 1.0 必做）：GAP-03 动态下标元素移出/未初始化根 Box·Ref 字段/FnMut/FnOnce/`*r` 引用 T/自定义迭代器/OQ-U-07/08/09/线程锁 SMP；GAP-07 `validate`/EFAULT/页表/CR3/32 位 hosted-内核堆/`cap_revoke_all(domain)`/TOCTOU/DMA；GAP-25 H3 连续夜间/Linux 宿主原生全量/多机 RSS/parser 形式等价/liveness worklist（readall 40k 14.9s）；GAP-19/GL-04f 余项（`if let`/`while let`/`let ... else`/元组·结构体模式 match/模式糖/`fmt` 折行）；GL-11c 余项（HashMap 其他键值/`Entry`/`for`/`try_with_capacity`；`Box<Vec<T>>` 下标/多级方法；std/async/TLS/threads）；GL-11a/b/d/f–k；GL-08/09/10；手册/dogfood/契约；COMMON-01。
- **GAP-03 仍 🟡；GAP-07/25/30 仍 🟡；GAP-19/GL-04f 仍 🟡（元组源/解构/结构体/`for (a,b)`/单元素元组已做；`if let`/模式糖/`fmt` 仍余）；Gate-L 未过、无发布**；诊断码 **102**；测试 **1678**；文法 69/95/17。
