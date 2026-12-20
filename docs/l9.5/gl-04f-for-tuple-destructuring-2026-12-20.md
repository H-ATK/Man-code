# GL-04f（易用/语法人体工程学）：`for (a, b) in xs` 元组解构遍历——parser 解析元组模式 + 体首 `let (a, b) = __man_for$…` 去糖（复用 R6）；文法 69 规则/91 样本/16 决策（D-G-16）；`tuple_syntax.rs` 3→5；测试 1673→1675；H3 仍过

> 台账：**B2** `docs/l9.5/mainline-40-rounds-2026-12-20-b2.md` R13（用户 2026-12-20 约 21:5x：清除旧批次待发送自动目标、重开 40 轮 B2 R1–R40、每轮结束自动下一轮）；起点 HEAD `8d08787`（B2-R12 收口）。
> 性质：**GL-04f（易用/语法糖，编译期去糖、零运行时成本）**——GAP-19 余项 `for (a,b)`（`crates/l-frontend/src/parser.rs`；`l-hir`/`l-mir`/`l-borrow` 零改动，仅 checker 帮助文案追加一句）；按 D91：语法/前端轮 → **precheck + 全量门 + 完整 conformance**（门含 grammar_contract/所有 lanc 测试）。
> 诊断码仍 **102**（零新码；复用 `E-PARSE-TOKEN`/`E-TYPE-MISMATCH`/`E-UNSUPPORTED`/`E-MOVE-OUT-OF-REF` 等）；内建名仍 **32 行**；**测试 1673 → 1675（+2：`tuple_syntax.rs` 3→5）**；**文法 68→69 规则 / 88→91 样本 / 15→16 决策（D-G-16）**。

## 1. 背景（GL-04f 余项 → R13）

- R5/R6/R8 已落地元组源语法/`let (a,b)` 解构/元组结构体；`for` 遍历仍只绑单个变量 → `for (a, b) in pairs` 是 GL-04f 明确余项（`if let`/`while let`/`let ... else`/`for (a,b)`/元组·结构体模式 match/单元素元组/模式糖/`fmt` 折行之一）。
- 现变通：`for p in pairs { let (a, b) = p; ... }`（可行但啰嗦）；且 `for` 目标只接受 Ident（`ForEach { var: String }`/`ForRangeStmt = "for" Ident`）。
- 复用面：R6 的 `let (a,b) = e` 已在 resolve 去糖（`__man_tup$<id>_<arity>` 临时 + 逐字段 `let`）；checker `tuple_like_items` 支持元组、元组结构体、`&`/`Box` 元组；lower/borrow 零改动。

## 2. 设计（B2-R13）——parser 解析元组目标 + 体首 `let` 去糖

- **parser**（`TokenKind::For`）：`for` 后若 `(` → `parse_tuple_pat(false)`（复用 let 元组模式：≥2 项；`[mut]` Ident / `_` / 嵌套 `TuplePat`）；否则原 Ident 逻辑（错误 help 补 `for (a, b) in xs` 示例）。
- **范围循环**：`for (a, b) in a..b` → `E-PARSE-TOKEN`「范围循环 `for i in a..b` 只能绑定单个变量，不能写元组解构」（help：元组解构用于集合遍历）；非 `..` → ForEach。
- **ForEach 元组目标去糖**：合成临时名 `__man_for$<file>_<start>_<end>`（取自元组模式 span；`$` 不在词法标识符内 → 用户不可能写出同名，文件内 span 唯一）；`ForEach { var: tmp, iter, body: [let (a,b) = tmp] + body.stmts }`（保留 `tail` 与 `span`）。AST 仅新增该合成 `Let` + `Expr::Path(tmp)`；**不新增 AST/HIR/MIR 形状/关键字**。
- **resolve**：ForEach 绑定 temp 为循环元素局部（与普通 `for p in pairs` 同路径）；体内 `let (a,b) = temp` 走 R6 解构去糖（`__man_tup$N_2` + 字段 `let a = …0; let b = …1`；嵌套再建子临时）；`_`/`mut`/嵌套均复用 R6；元素 Copy → temp 无 Drop；析构/作用域/循环每轮绑定沿用 for-each 既有 lowering（lower/borrow 零改动）。
- **checker**：ForEach 元素规则不变（值/数组/切片遍历 = 元素复制需 Copy；`&arr`/`&mut arr` Copy 元素保持复制；`&Vec<T>` → `&T`；非 Copy → `&T`/`&mut T`）；随后 `let (a,b) = temp` 由 R6 元数/元组类型校验。元素为 Copy 元组（`(i64,i64)`）、纯数据元组结构体（`Pair(i64,i64)`）→ 值/数组/切片/`&arr`/`&mut arr`/`&v`/`&mut v`（`&v` 时 bind `&(i64,i64)`，R6 支持 `&` 元组按 Copy 字段解构）均可。
- **checker 帮助文案**：`E-UNSUPPORTED`（值遍历非 Copy 元素）原 help 前段保留（`for_borrow.rs` 断言子串不变），追加「元组解构 `for (a, b) in xs` 要求元素可复制（如 `(i64, i64)`/`Pair(i64, i64)`）——含 owned 字段请用下标/`&v` 单变量借用」。
- **文法**：`ForEachStmt = "for" ForBind "in" Expr Block`；新增 `ForBind = Ident | TuplePat`（`ForRangeStmt` 仍 `Ident`）；EBNF 注释；`grammar-samples.json` 增 G-S-89（accept `for (a,b) in xs`）/G-S-90（reject `for (a,b) in 0..3`）/G-S-91（`ForBind` accept，满足逐规则覆盖）；`grammar-decisions.json` 增 **D-G-16**；05 章 §4.1.1 EBNF 块逐字同步（`grammar_doc_copy_is_in_sync`）。

## 3. 行为（探针 + 测试；`--run` exit 0）
| 形态 | 结果 |
|---|---|
| `for (a,b) in v`（`Vec<(i64,i64)>` 值，Copy 元素） | 和 10；run 0 |
| `for (a,b) in &v` / `&mut v`（Copy 元组，bind `&(i64,i64)`/`&mut (i64,i64)`；R6 按 Copy 字段解构） | 和 10；run 0 |
| 数组值 `[(i64,i64);3]` | `a*b` 和 44；run 0 |
| `&[T]` 切片参数 | 差和 23；run 0 |
| `&arr` / `&mut arr`（Copy 元素保持复制） | 和 37 / 10；run 0 |
| 元组结构体数组 `[Pair;2]`（R6 `tuple_like_items`） | 和 10；run 0 |
| 嵌套 `((a, _), mut c)` + `_` 通配 + `mut` 元素 | 34；run 0 |
| `continue`/`break` 于解构循环体 | 8；run 0 |
| `let (a,b) = &t`（Copy 元组引用；R6 既有） | 30；run 0（探针；非 for 语法） |
| `for (a,b) in 0..3` | `E-PARSE-TOKEN`「只能绑定单个变量」 |
| `for (a) in arr` / `for () in arr` | `E-PARSE-TOKEN`（「至少需要 2 项」/「`for` 元组解构至少需要 2 项」） |
| `for (a,b,c) in arr`（元素 `(i64,i64)`） | `E-TYPE-MISMATCH`「元组模式有 3 项，却匹配 `(i64, i64)`（2 项）」 |
| `for (a,b) in nums`（`[i64;2]`） | `E-TYPE-MISMATCH`「元组模式（2 项）需要元组值/元组结构体…却得到 `i64`」 |
| `for (a,b) in 40i64` | `E-UNSUPPORTED`「只能遍历切片、数组或 `Vec<T>`…」 |
| `for (a,b) in v`（`Vec<(String,i64)>` 值） | `E-UNSUPPORTED`「不是 Copy」（help 追加元组解构说明） |
| `for (a,b) in &v`（owned 元组） | `E-MOVE-OUT-OF-REF`「不能通过引用/解引用移出 owned 值（`__man_tup$3_2`）」——R6 引用元组移出 owned 字段的既有边界（错误内临时名） |

## 4. 测试与文法合同
- **`tuple_syntax.rs` 3→5**（测试 1673→1675；bins 127）：
  - `for_tuple_destructuring_iterates_copy_elements`：`vec_sum`（值）、`arr_sum`、`slice_sum`（`&[T]`）、`arr_ref_sum`、`arr_mut_ref_sum`、`pair_sum`、`nested_sum`、`break_continue_sum`、`vec_ref_sum`（`&v`）、`vec_ref_mut_sum`（`&mut v`）；主函数逐一断言 `--run` exit 0；MIR：`.0` ≥2、`.1` ≥2、`vec_push` ≥2、`switch copy _` ≥8。
  - `for_tuple_destructuring_diagnostics`：8 负例（见上表：范围/单项/空、元数、非元组、非迭代源、owned 值、owned `&v`）。
- **文法合同**（`l-frontend --test grammar_contract` 5/5 过）：`man-grammar.ebnf` **69 规则**（新增 `ForBind`）；`grammar-samples.json` **91 样本**（+G-S-89/90/91）；`grammar-decisions.json` **16 决策**（+D-G-16）；全部规则被样本覆盖；05 章 EBNF 块与机器文件逐字一致。
- **回归**：`for_borrow`（含帮助断言）、`tuple_struct` 2、`checks` 383/1 ignored、`array_init` 2、`array_elem_flags` 2、`init_flow` 10、`box_field_move` 4、`box_heap` 5、`field_moves` 3、`move_borrow`、`nll` 2、`enum_drop` 3、`partial_init` 2、`real_bench` 5、`closure_owned_capture` 3、`ref_container_borrow` 2、`hashmap` 5、`target32_*`、`user_addr_limit_32` 3、`cli` 64、`fmt` 7、`test_cmd` 26、`dap` 107 全过；`l-frontend`/`l-types`/`l-hir`/`l-mir`/`l-borrow`/`l-codegen-llvm` 全过。
- `evidence-counts -Update`：bins **127**、tests **1679**、ignored 6、cargo-passed **1673**、门预期 **1675** = manifest ✓。

## 5. 性能/H3（B2-R13 后）
`scripts\stress-h3.ps1 -Scale 1.0`（2026-12-21 05:5x）：10k-fn 2.00s/186.8MB；10k-fields 0.24s/4.7MB；**100k-lines 2.30s/250.7MB**（预算 10s/2048MB）；200-deep 0.25s exit1；many-blocks-4k 0.80s/50.4MB；test 5.65s；**H3 STRESS PASSED**（硬预算下）；R13 只改 parser（`for` 目标解析/去糖）+ checker 文案 + 文法/文档；H3 用例无 `for (a,b)`；100k 行 2.16→2.30s（噪声内）；readall 40k 不受影响（R7 边界 ~14.9s）。

## 6. precheck、门、提交（回填）
- 测试数：1673 → **1675**（+2）；诊断码 **102**；内建名 **32 行**；文法 69/91/16。
- precheck（2026-12-21 04:25:29–04:30:10，≈280.6s；开跑 HEAD `8d08787`（B2-R12 收口；修复 AI 窗口 423–462 已收尾；D91 门中只读/待命）+R13）：musl 0、crates 0、lanc 定向 0、**clippy 0**、fmt 0、evidence-counts 0 → **67 行 / 990 passed / 0 failed / 1 ignored**（`tuple_syntax` 5、`for_borrow`、`tuple_struct` 2、`checks` 383/1 ignored、`array_init` 2、`array_elem_flags` 2、`init_flow` 10、`box_field_move` 4、`box_heap` 5、`field_moves` 3、`move_borrow`、`nll` 2、`enum_drop` 3、`partial_init` 2、`real_bench` 5、`closure_owned_capture` 3、`ref_container_borrow` 2、`hashmap` 5、`target32_heap` 2、`target32_layout` 3、`user_addr_limit_32` 3、`cli` 64、`fmt` 7、`test_cmd` 26、`dap` 107、`l-frontend`（含 `grammar_contract` 5：69 规则/91 样本/16 决策/05 同步）/`l-types`/`l-hir`/`l-mir`/`l-borrow`/`l-codegen-llvm` 等；未含 conformance 15）。
- **官方门尝试 1 通过（2026-12-21 04:30:10–04:40:36，≈625.9s；开跑 HEAD `8d08787`（B2-R12 收口；树含 R13 未提交改动；D91 门中修复 AI 只读/待命 → 窗内无提交）**：**exit 0 / 1675 passed / 0 failed / 6 ignored / 144 行 / 625.9s / `QUALITY GATE PASSED` / 门后孤儿 0**；fmt 0、clippy 0、Linux musl 过；QEMU boot smoke + H1 fuzz；`tuple_syntax` 5、`for_borrow`、`tuple_struct` 2、`checks` 383/1 ignored、`array_init` 2、`array_elem_flags` 2、`init_flow` 10、`box_field_move` 4、`conformance` 15（完整）、`grammar_contract` 5（69 规则/91 样本/16 决策/05 同步）、`real_bench` 5、`nll` 2、`cli` 64、`dap` 107 等；`evidence counts` 门内 `EVIDENCE COUNTS OK`。**P-51**：窗内无提交（`8d08787..HEAD` 空）→ 无需 P-51 复跑（门即稳定树）；**最终 1675 = 门 1675 + 0**（R12 1673 + `tuple_syntax` +2）。**D91 实测**：precheck 1 次 + 门 1 次；无门重试/无并发 flake；门 625.9s；一次通过；conformance 完整。
- **P-51**：窗内无提交 → 无需 P-51 复跑（门即稳定树；R13 改动在门快照工作树内）；见上。
- 最终：**1675 = 门 1675 + 0**；**提交**：**`2eee22a`**（parser + checker 帮助 + `tuple_syntax.rs` 3→5 + 文法 EBNF/样本/决策 + 05 同步 + `evidence-counts.json`、R13 证据、P-92、21 §325、22 GAP-19、17 GL-04f、三环 + 状态提交）；CI：R12 `8d08787` ci+release success（`cee1876` 无 runs）；**R13 `2eee22a` 推送后 pending（B2-R14 回填）**；**门后孤儿 0**。

## 7. 边界（如实）与后续
- **仅集合遍历**：范围循环 `for (a,b) in a..b` 语法拒绝（`E-PARSE-TOKEN`）；`for (a) in xs`/`for () in xs` 语法拒绝。
- **元素须可复制**：Copy 元组/纯数据元组结构体（`(i64,i64)`/`Pair(i64,i64)`）→ 值/数组/切片/`&arr`/`&mut arr`/`&v`/`&mut v` 均可用；**含 owned 字段的元组**（`(String,i64)`）：值遍历 → `E-UNSUPPORTED`（元素复制规则）；`&v`/`&arr` 借用遍历 → `E-MOVE-OUT-OF-REF`（R6 引用元组移出 owned 字段既有边界，错误消息含合成临时名 `__man_tup$…`，本轮未美化）；变通：`for i in 0..len` 下标，或单变量 `for p in &v` 后手动取字段/借用（`&p.0`）。
- **未做/未测**：`for (a, b) in &mut v` 对元素赋值（`a = …` 写回原元素）不支持（解构按 Copy 复制，不写回；仅读取可用）；元组模式 match/`if let`/`while let`/`let ... else`、单元素元组 `(e,)`、`for (a, (b, c))` 之外的模式糖仍缺；`for` 元组目标在 **const fn** 里的 const-eval 路径（const for-each 已支持数组；元组模式去糖为 `let`，`const fn` 的 let 解构支持未单独测）；`for` 目标带 `mut` 外层（`for mut (a,b)`）不支持（元素 `mut` 用 `for (mut a, b)`）；`for (a, b) in xs` 与标签/`break` 值（Man 无标签）无关。
- **验证口径**：`for` 去糖为 `let (a,b) = temp` + R6 元组解构；以两路 `--run` 值断言（10 个函数）+ 8 负例诊断 + MIR `.0/.1` + 文法合同（69/91/16 + 规则覆盖 + 05 同步）+ 既有 for_borrow/check 全过为证据；未做形式化 parser 等价证明（GAP-25 仍余 parser 形式等价）。
- 仍缺（D90 全部 1.0 必做）：GAP-03 动态下标元素移出/未初始化根 Box·Ref 字段/FnMut/FnOnce/`*r` 引用 T/自定义迭代器/OQ-U-07/08/09/线程锁 SMP；GAP-07 `validate`/EFAULT/页表/CR3/32 位 hosted-内核堆/`cap_revoke_all(domain)`/TOCTOU/DMA；GAP-25 H3 连续夜间/Linux 宿主原生全量/多机 RSS/parser 形式等价/liveness worklist（readall 40k 14.9s）；GAP-19/GL-04f 余项（`if let`/`while let`/`let ... else`/元组·结构体模式 match/单元素元组/模式糖/`fmt` 折行）；GL-11c 余项（HashMap 其他键值/`Entry`/`for`/`try_with_capacity`；`Box` 剩余；std/async/TLS/threads）；GL-11a/b/d/f–k；GL-08/09/10；手册/dogfood/契约；COMMON-01。
- **GAP-03 仍 🟡；GAP-07/25/30 仍 🟡；GAP-19/GL-04f 仍 🟡（元组源/解构/结构体/`for (a,b)` 已做；`if let`/match 模式/单元素元组/模式糖/`fmt` 仍余）；Gate-L 未过、无发布**；诊断码 **102**；测试 **1675**；文法 69/91/16。
