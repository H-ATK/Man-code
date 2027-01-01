# GL-04f 语法人体工程学 —— S0 盘点与切片计划（2027-01-01；闭环 GAP-19 余项）

> 状态：**S0 盘点/计划 + 部分实现已落**（2027-01-01：fmt canonical 折行 `124ca8a95`、块尾值规则 `1265bada9`、命名/风格/诊断文案规范 `b670cb10e`；其余未做）。GL-04f / GAP-19 **未关闭**；不称已实现；不新增 Gate/第六模式/方言。
> 写域：本文件（+ 提交时状态回填）；不改 `crates/**`。依据：`设计文档/05` §4.8、`设计文档/22` GAP-19、`规划清单/Man三环Gate清单.md` GL-04f、`设计文档/14` 折行注（L6e-2）、`crates/lanc/src/fmt.rs`、`crates/lanc/tests/{fmt,tuple_syntax,tuple_struct}.rs`。

## 1. 现状盘点（2027-01-01；只写查到的事实）

| GAP-19 关闭条件 | 现状 | 证据/缺口 |
|---|---|---|
| ① `@` 插值规范表（类型/转义/格式说明符/`Display`/四入口/编译期展开/诊断） | 🟡 **部分**：`@name`/`@{expr}` 阶段 A–D 已落（`print`/`kprint`/`format_into` 零分配路径；`format` 才分配）；`@{}` 接受 `&str`/`&mut str`/切片/表达式；缺：**格式说明符（宽度/进制/精度）未设计**、`Display` 边界/类型矩阵未写全 | 05 §4.8 表；13 §13.3.7（`at_brace_accepts_str_values` 等） |
| ② 表达式导向 + 块尾值规则写死并实现（块尾必须 `()`/`!`，否则报错） | 🟡 **部分**：文法有 `Block/TailExpr`（05 §4.4）；`if`/`match` 表达式部分支持；**块尾值规则未写死**（05 §4.8 自标） | 05 §4.4/§4.8；需定「语句位 vs 表达式位」边界与诊断后再实现 |
| ③ 绑定模式 + `if let`/`while let` + `let ... else` + guard（至少前三个） | ⬜ **未设计**：`let` 模式仅 `Ident`/`_`/`TuplePat`；`while` 无 `while let`（`while let` 报 `E-PARSE-TOKEN`）；`if let`/`let else` 无文法 | 05 §3 `let`/`while` 行；05 §4.8 表「未设计（GAP-19；P0-18 裸绑定）」 |
| ④ `fmt` 折行 canonical 规则 + 幂等/语义不变测试 | ⬜ **未做**：`lanc fmt` 只做 4 件事（按嵌套缩进/去行尾空白/tab→空格/压空行）；**只缩进不折行**；折行规则未写 | 14 章 L6e-2 折行注；`crates/lanc/src/fmt.rs` 头注释；`tests/fmt.rs` 7 tests（缩进/幂等/token 流/check/lex 错/BOM/括号续行/CRLF） |
| ⑤ 《语法糖清单与去糖规则》每 edition ≤5、编译期去糖、零成本、无隐藏分配、格式稳定 | 🟡 **清单已存在**（05 §4.8，规范性）；表内 `if`/`match` 🟡、模式糖 ⬜、`@` 格式说明符 ⬜；「每糖去糖前后可对照测试」未逐条强制 | 05 §4.8；D74 |
| ⑥ 命名/风格/诊断文案规范 + 手册示例 | ⬜ **未单列**（无「命名/风格/诊断文案」专章；手册示例依赖 GL-05） | 13/14/05 零散；需确认 03 是否补节 |
| ⑦ 回归：示例代码行数对比 C/Rust、新手 30 分钟、`fmt` 幂等 | ⬜ 未做（`fmt` 幂等已有；行数对比/新手测试未做；依赖 GL-05 手册/GL-08 host std） | 17/22 GAP-19 |

**已落且不回退**：元组源语法 `(a,b)`/`t.0`/嵌套/`(e,)` 单元素/`for (a,b) in ...`/元组结构体（`tuple_syntax.rs` 6、`tuple_struct.rs`）；`@` 基础插值；`fmt` 缩进/幂等；05 §4.8 清单。

## 2. 切片（S1..S7；每片独立可测、单提交+push；S0 已完成）

| 片 | 内容 | 验收（定向） | 依赖/风险 |
|---|---|---|---|
| **S1 规范** | 05：块尾值规则写死、`if let`/`while let`/`let else`（+guard 是否 v1）文法与语义、`@` 格式说明符/`Display` 矩阵与转义、四入口边界；04/14：`fmt` canonical 折行规则（可换行位置/不改语义/幂等）；03：命名/风格/诊断文案节；05 §4.8 清单同步 | 文档一致性（05/03/04/13/14/17）；**不实现、不关 GAP** | 先定规则再写代码（避免"半个语法"）；`if let` 与 `if` 表达式/`let` 歧义；guard 可能推迟 1.x（GAP-19 允许至少前三个） |
| **S2 块尾值规则实现** | 按 S1 规则：语句位块尾非 `()`/`!` → 诊断；表达式位保持；诊断码优先复用既有（避免新码）/需要新码时按码表流程 | 正例/负例/回归（`if`/`match` 表达式、既有测试不退化） | 既有代码可能依赖宽松块尾 → 先盘点测试/示例；冲突处先报告不改语义 |
| **S3 `if let` + `while let`** | parser/AST → resolve/check → lower/MIR（去糖为 `match`/循环）；正负例（模式不匹配分支、穷尽/不可反驳、移动语义） | 新测试文件 `crates/lanc/tests/pattern_sugar.rs`（正/负/O 级一致/运行期值） | 与 `match`/`for`/既有模式规则对齐；不新增第六模式；MIR/borrow 不动语义 |
| **S4 `let ... else`** | `let 模式 = expr else { 发散块 }`；else 块必须发散（`!`/`return`/`break`/`continue`/panic）；诊断复用类型/发散检查 | 正负例（非发散 else 报错；绑定作用域）；回归 | 与块尾值规则/S3 共同文法；`!` 发散检查既有能力 |
| **S5 `@` 格式说明符 + `Display`** | 宽度/进制/精度（按 S1 表）；`Display` 仅 Format 入口；非 Format 入口不隐式分配回归；四入口（`print`/`kprint`/`format_into`/`format`）一致 | `@` 定向测试（各说明符/转义/类型不匹配 `E-FORMAT-TYPE`/零分配路径 IR 或 token 对照）；既有 `at_brace_*` 回归 | 零成本/无隐藏分配约束；格式稳定性（去糖后同输出） |
| **S6 `fmt` 折行** | 按 S1 canonical 规则实现折行；`--check` 报未格式化；幂等/token 流不变/语义不变（可对照 `--emit-mir` 或 token 流） | `fmt.rs` 新测试（折行/幂等/token 流/续行/CRLF）；既有 7 tests 回归 | 换行有语义（Man 无分号）→ 只能在 S1 定义的安全位置折；大量 Man 源文件格式可能变化 → 不重排既有测试期望，写明行为变化 |
| **S7 验收/回归** | 05 §4.8 清单更新（每个糖"去糖前后可对照"）；示例行数对比 C/Rust、新手 30 分钟（依赖 GL-05/GL-08）、`fmt` 幂等；17/Gate 证据条目（**不关 GAP-19 除非 Lead/验收确认**） | 逐条证据报告 | 依赖 GL-05 手册/GL-08 host std；不在 D514 中期做全量门/性能 |

**建议顺序**：S1 → S2 → S3 → S4 → S5 → S6 → S7。S1/S2/S5/S6 不依赖 GL-08；S3/S4 独立于 GL-08；S7 的示例/新手项依赖 GL-05/GL-08。

## 3. 非目标 / 边界

- 不做 `printf`/`{}` 风格格式化（已定不做）；不做第六模式/新方言；不做标签循环/guard 若 S1 判定后置（GAP-19 关闭条件允许至少 `if let`/`while let`/`let else` 三件）。
- 不改既有语法语义（元组/`@` 基础/for/`?` 等）；不把糖变成运行期机制；不隐藏分配/控制流。
- 不称 GL-04f/GAP-19 关闭；不新开 Gate/IR/P0；不写编辑器/UI/Pure 代码；不发布/tag。
- 中期仍按 D514：编译 + fmt + 定向测试/相关回归 + diff 自审，每片提交+push 继续；全量门/完整 conformance/独立复核留最终验证阶段。

## 4. 风险与待定（S1 需拍板）

1. **块尾值规则严格化**：既有测试/示例是否依赖"语句位块尾带值"？S2 前先 grep/定向跑确认；若冲突大，S1 定义宽松/严格档并说明迁移（不静默降级、不删覆盖）。
2. **`if let` 与 `if` 表达式歧义**：`if let P = e { } else { }` 的解析顺序与 `if` 条件表达式边界，S1 文法写死；`let else` else 块必须发散。
3. **guard**：是否 v1（GAP-19 说"至少前三个"）；若做，放 S4 后单独片。
4. **`@` 格式说明符**：语法形态（`@{expr:spec}`？）与类型矩阵需与 03/13/05 一致；`Display` 是 trait 还是内建？写死后再实现。
5. **`fmt` 折行**：Man 用换行分语句 → 可换行位置必须"语法安全"（括号内/`,`/二元运算符后等）；不改变 token 序列/语义是硬验收。
6. **文档 token 预算**：05/03/13/14 增量需控体量（D509；入口不堆细节）。

## 5. 与其它项关系

- `@` 格式说明符/`Display` 与 GL-04b 用户泛型/const 泛型无关；`fmt` 折行只动空白；S3/S4 不改 borrow/MIR 规则（去糖为既有 `match`/控制流）。
- S7 的"新手 30 分钟/示例行数"依赖 GL-05 手册与 GL-08 host std；不因此把 GL-04f 余项后置出 1.0（D103/D171）。
- 本计划不关闭任何 GL/GAP/IR；状态只认 `status/manifest.json` + `HANDOFF.md`。

## 6. 落点与续点（2027-01-01；D524 自动续轮）

**已落（GL-04f 部分；GAP-19 仍 OPEN）**

- **fmt canonical 折行**：`124ca8a95`（04 §3.1.5 / 14 §3.6.1 F6；`crates/lanc/src/fmt.rs`：行宽 100 字符、仅 `()`/`[]` 内 `,` 后折行、续行按既有层级公式、无安全断点不动；`tests/fmt.rs` 9 tests；幂等/--check 稳定/非换行 token 序列不变）。
- **块尾值规则**：`1265bada9`（05 §3.8.1 写死：v1 块全是语句位，函数/闭包显式 `return`、`if` 只能作语句，块尾必须 `()`/`!`，否则新码 `E-BLOCK-TAIL`；`crates/l-hir/src/check.rs::check_block`；codes 105→106；`lanc/tests/block_tail.rs` 6 tests；`checks` 406/406 回归）。
- **命名/风格/诊断文案规范**：`b670cb10e`（03 §9；GAP-19 条件 6 规范面；手册示例仍属 GL-05 未做）。
- 顺带修：`1d336d0d9` conformance 陈旧负例（GL-04b 后 `user_generic` 泛型 struct 已支持 → 改 `user_generic_trait_decl`：泛型 trait 仍 `E-UNSUPPORTED`）；`ca753a237` fmt dead_code 清理。

**续点（下一步，未开始）**

1. **`if let` / `while let`**（GAP-19 条件 3）：`match` 臂**不支持块体**（`=> { ... }` 报 E-PARSE-EXPR），`if` 只能作语句 → 需新增 AST `Stmt::IfLet`/`Stmt::WhileLet`（复用 `MatchPat`）→ HIR（`HirStmt::IfLet`/`WhileLet`，或先加 `HirExprKind::Block`）→ parser（`if`/`while` 后遇 `let`）、resolve、check（模式绑定作用域 + scrutinee 类型）、lower（枚举 tag switch/字面量比较 + 绑定局部 + 循环栈/作用域；参考 `lower_if`/`lower_while`/`lower_match`/`lower_match_literals`）。注意 `HirStmt` 穷尽匹配：check.rs 3 处、lower.rs ~8–10 处、lanc audit.rs 2 / hover.rs 1、resolve.rs 2 处；`ast::Stmt` 在 mono/dump 等也可能需加 arm。测试建议新文件 `crates/lanc/tests/pattern_sugar.rs`。
2. **`let ... else`**：else 块必须发散；绑定进入外层作用域（不能直接去糖成 `match` 臂——臂体不是语句块）；可在 resolve/lower 用「先求值临时 → tag/字面量测试 → 失败走发散块 → 成功绑定」实现。
3. **`@` 格式说明符 + `Display`**（05 §4.8 表）：先写 S1 规范（语法形态/类型矩阵/四入口边界），再改 `FormatPart` 链（跨 ~15 文件：parser/ast/hir/resolve/check/lower/mir/emit/print/dce/verify/move_check/mono/dump/audit）。
4. 语法糖清单逐条「去糖前后 token/IR 可对照」测试；手册示例与示例行数/新手回归（依赖 GL-05/GL-08）。
5. 完成后按 D524 一次性写 ≤30 行落点总结 + 更新本计划状态/HANDOFF/manifest（GAP-19/GL-04f **不关闭**，除非 Lead/验收确认）。

**测试注意**：`#[panic_handler]` 头必需；`print "..."` 是语句不是表达式；`()` 字面量不支持（unit 尾用 `fn u() { return }` 调用的尾）；`E-BLOCK-TAIL` 为 `codes::ALL` 第 106 码（18 章已重生成）。

**更新（2027-01-01 后继轮）**：`if let` / `while let` 已落（05 §3.8.2/§4.8；EBNF `IfLetStmt`/`WhileLetStmt` + 样本 G-S-96..98；`crates/lanc/tests/pattern_sugar.rs` 14 tests；`HirExprKind::Block` 分支体；`lower_match(_literals)` 分支压 `branch_bases`、`Semi(Match/Block)` 不物化结果临时）。**续点余项**：`let ... else`/guard（未设计）、`@` 格式说明符/`Display`、语法糖去糖对照、手册示例/行数对比/新手回归。

**更新（2027-01-01 再续）**：`let ... else` 已落（05 §3.8.2/§4.8；EBNF `LetElseStmt` + 样本 G-S-99/100；`crates/lanc/tests/let_else.rs` 11 tests；`HirStmt::LetElse`；else 必须发散；owned 载荷绑定 v1 显式拒绝；`mut` 可反驳模式不支持）。**续点余项**：guard（未设计）、`@` 格式说明符/`Display`、语法糖去糖对照、手册示例/行数对比/新手回归。

**更新（2027-01-01 再续 2）**：`@` 规范表现状表已写（13 §13.3.7；05 §4.8 指向）；新增 `crates/lanc/tests/at_format.rs` 5 tests；修正 13 §13.3.7-f 两处陈旧「无测试」标注。**续点余项**：guard（未设计）、`@` 格式说明符/`Display`、语法糖去糖对照、手册示例/行数对比/新手回归。

**更新（2027-01-01 再续 3）**：新增 `crates/lanc/tests/sugar_desugar.rs` 5 对去糖对照（运行结果一致）；05 §4.8 验收/22 现状更新。**续点余项**：guard（未设计）、`@` 格式说明符/`Display`、token/IR 级逐糖去糖对照、手册示例/行数对比/新手回归。
