# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> 当前更新：**2026-12-19 主线 40 轮 · R4/40（GL-11a 长度位置常量表达式）完成**：提交 **`777f7e1`**；官方门 **1369 / 486.1s / 门后孤儿 0**；R1/R2/R3 CI 均 success；下一轮 R5 自动开始。40 轮台账：`docs/l9.5/mainline-40-rounds-2026-12-19.md`。HANDOFF 只保留当前（旧稿归档 `Man本地文件\HANDOFF-archive-20261219.md`）。
> 文件名：`C:\Users\20823\Desktop\Man交接清单.md`（镜像 `workspace/planning/Man交接清单.md`；已加入 `workspace/restore/workspace-manifest.json`）。
> **双 AI 协作（用户 2026-12-19；`Man语言-待修清单.md` 顶部「双 AI 简化规则」+ `AGENTS.md`）**：同仓库/同路径、**不拆 worktree、不新建交接文件**；**主线 AI 把“需要修”的功能直接写进 `Man语言-待修清单.md` 原位置**（写前抢 `C:\Users\20823\Desktop\Man本地文件\ai-write.lock` 目录锁 → 重读 → 改 → 原子写 → 释放）；修复 AI 直接读、认领、修复、删除；**主线自己继续的留 evidence**；共享文件/提交/全量门同一时间只一个 AI；禁 `git add -A`、WIP 未清零禁 `github-sync.ps1`。

## 一、当前进行到哪一步

- **主线 40 轮（用户 2026-12-19：“继续。每轮结束后自动下一轮。直接开40轮”）**：当前 **R4/40 完成**；自动下一轮 = **R5/40**。
  - **R4：长度位置常量表达式**：`[T; Expr]` / `[v; Expr]` 直接解析表达式（AST `Box<Expr>`）；resolve 提前类型推断+求值：整数/bool/char 字面量、常量引用链、一元 `-`/`!`、整数 `+ - * / % & | ^ << >>`、`as` 到整数（含 bool/char→整数）；**无后缀整数在长度上下文默认 i64**、二元从已知整数侧传播；混合整数类型/bool·char·f64 结果/负值 → `E-TYPE-MISMATCH`；未定义 → `E-RESOLVE-UNDEFINED`；溢出/除零/移位/循环/比较·浮点·调用 → `E-UNSUPPORTED`；比较/逻辑/浮点常量求值暂不支持；不完整表达式 parser 报 `E-PARSE-EXPR`/`E-PARSE-TOKEN`。结构体字段/静态/参数/返回/嵌套数组均可用。
  - 测试：新 `crates/lanc/tests/const_len_expr.rs` **3 项**（22 负例）；`const_array_len.rs` 消息/边界更新；`grammar_contract` 4/4；定向回归 **386 passed / 0 failed / 1 ignored**；全仓 **1365→1369**（修复 AI 270 dap +1；R4 +3；官方门确认）。
  - 证据：`docs/l9.5/gl-11a-const-len-expr-2026-12-19.md`、21 §254、台账；`KNOWN_PITFALLS` P-20 更新；EBNF/样本 G-S-27..30/05 §4.1.1 同步。
  - 门/孤儿：**官方门 exit 0 / 1369 passed / 0 failed / 6 ignored / 99 result 行 / 486.1s / `QUALITY GATE PASSED`**（fmt/clippy/Linux musl 过；QEMU boot smoke 1 + H1 fuzz 1）；**门后孤儿 0**。
  - 提交：**`777f7e1`**（feature/docs；状态提交紧随其后）；CI 推送后触发（pending；R5 回填）。**R1 CI** `50427510466` success；**R2 CI** `50429056611` success；**R3 CI** `50431475477` success。
- **修复支线（均已提交，main）**：
  - 266 `94f56a6`、267 `d1e5128`、268 `da28892`、269 `b345a57`（DAP 固定数组 >32 字段/下标；`dap 36→37`、`bin 57→58`；`1358→1360`）、**270 `f82045f`**（DAP `Vec`/`&[T]` 展开 8→32；`dap 37→38`；`1365→1366`）。
  - 修复 AI 下一轮继续待修（DAP 剩余、`lanc test` 剩余、Vec/String 小缺口等；剩 271–272 额度）。
- **待修清单**：主线继续项（嵌套聚合读/枚举/字符串/非零指针/const fn/fuel/const 泛型/位域/编译期断言/长度里的比较·逻辑·浮点求值）留 evidence，**不写待修清单**。镜像与桌面一致（`sync-workspace -Check` 通过）。
- **当前工作树**：主线 R4 已提交（`777f7e1` + 状态提交）；工作树干净；修复 AI 270 已提交；无 worktree、无 `feature/gate-l` 分支。
- **边界**：**Gate-L 未过、无发布**；剩余 P0 = GAP-03/07/25；GAP-28 🟡 部分。

## 二、下一步

- **主线 AI（自动下一轮）**：**R5/40**——嵌套聚合 `const` 读取（`const NESTED: [[i64; 2]; 2]` 的读取/元素/字段；当前 `const` 读只支持标量+单层聚合，`static` 初值已支持嵌套）；之后 R6 枚举常量、R7 编译期断言、R8–R10 位域/寄存器布局、R11 `const fn`/fuel、R12 GL-11a 收口审计……；按台账 40 轮计划推进（GL-11a 收尾 → P0 GAP-03/07/25 → GL-11b → GL-11c → GL-11d/GL-11f–k → GL-08/09/10/手册/契约）。
- **修复 AI**：完成 270（DAP Vec 展开 32）提交；继续待修清单（DAP 剩余、`lanc test` 剩余、Vec/String 小缺口等）；只修支线，不碰主线 core。
- **Lead/用户**：合并/统一门以 GitHub 为准；对外只写“开发中 / Gate-L 未过 / 未发布”。
- **注意**：同一时间只一个全量门；发现修复 AI WIP 编译/测试不过时不要跑全量门（等其提交）；跑前看进程。

## 三、本轮（主线 R4）新增/改动文件

- 代码：`l-frontend/src/{ast,dump,parser}.rs`（`Type::Array.len`/`Expr::Repeat.count` → `Box<Expr>`；删 `ConstArg`；`parse_expr`；`dump::expr`）；`l-hir/src/resolve.rs`（`LenTy::Other`/`LenExprErr`/`check_len_names`/`infer_len_expr_ty`/`resolve_const_len_expr`/`eval_len_value` 统一）；`lanc/src/doc.rs`。
- 测试：`crates/lanc/tests/const_len_expr.rs`（新，3 项）；`const_array_len.rs`（消息/边界更新）；`grammar-samples.json` G-S-27..30。
- 文档：`docs/l9.5/gl-11a-const-len-expr-2026-12-19.md`（新）、`docs/l9.5/mainline-40-rounds-2026-12-19.md`、`docs/l9.5/gl-11a-const-array-len-2026-12-19.md`；`KNOWN_PITFALLS.md` P-20；`docs/spec/man-grammar.ebnf`、`docs/spec/grammar-samples.json`；设计文档 05/06/08/17/19/20/21/22、三环、手册 §2.7（+桌面 HTML）；`HANDOFF.md`、`status/manifest.json`、`workspace/` 镜像。
- 修复 AI 本时段：270 WIP（未提交，不属本轮主线文件）。
