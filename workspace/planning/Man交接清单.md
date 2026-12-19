# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> 当前更新：**2026-12-19 主线 40 轮 · R11/40（`const fn` 最小可用 + fuel）完成**：提交 **`368bd21`**；官方门 **1404 / 675.4s / 门后孤儿 0**（含修复 AI 277 仅测试 dap +2；门树=最终树）；R1–R10、273–277 CI 均 success；**诊断码 100** 不变；下一轮 R12 自动开始。40 轮台账：`docs/l9.5/mainline-40-rounds-2026-12-19.md`。HANDOFF 只保留当前（旧稿归档 `Man本地文件\HANDOFF-archive-20261219.md`）。
> 文件名：`C:\Users\20823\Desktop\Man交接清单.md`（镜像 `workspace/planning/Man交接清单.md`；已加入 `workspace/restore/workspace-manifest.json`）。
> **双 AI 协作（用户 2026-12-19；`Man语言-待修清单.md` 顶部「双 AI 简化规则」+ `AGENTS.md`）**：同仓库/同路径、**不拆 worktree、不新建交接文件**；**主线 AI 把“需要修”的功能直接写进 `Man语言-待修清单.md` 原位置**（写前抢 `C:\Users\20823\Desktop\Man本地文件\ai-write.lock` 目录锁 → 重读 → 改 → 原子写 → 释放）；修复 AI 直接读、认领、修复、删除；**主线自己继续的留 evidence**；共享文件/提交/全量门同一时间只一个 AI；禁 `git add -A`、WIP 未清零禁 `github-sync.ps1`。

## 一、当前进行到哪一步

- **主线 40 轮（用户 2026-12-19：“继续。每轮结束后自动下一轮。直接开40轮”）**：当前 **R11/40 完成**；自动下一轮 = **R12/40**。
  - **R11：`const fn` 最小可用 + fuel**：语法 `const fn name(params) [-> Ret] { body }`（`const` 后紧跟 `fn`；`const NAME: T = ...` 不变；EBNF `FnItem` 加 `[ "const" ]` 仍 65 条；样本 G-S-36..38；dump 打印 `const fn`）；**常量求值器展开调用**：参数绑定、`let`（不可变、须初值）、`return`、`if`/`else`、`assert(cond)` 语句、嵌套/多级调用、读 `const`、既有常量表达式方言；可用于 `const`/`static` 初值、`const _: () = assert(...)`；**运行期仍是普通函数**（循环/赋值等运行期用法不受限；codegen/checker 未改）。
  - **边界**：非 `const fn` 调用 → `E-UNSUPPORTED`「函数调用不是常量（`x` 不是 `const fn`）」（保留旧子串）；递归 → 「递归调用暂不支持」；嵌套 >32 层 → 「嵌套过深（上限 32 层）」；fuel=1024 次调用 → 「超出 fuel 上限」（测试 2047 次满二叉树触发）；循环 → 「暂不支持循环」；赋值 → 「暂不支持赋值」；`unsafe`/`unchecked`/`break`/`continue` 常量求值显式报错；`const fn` 内 `assert` 假 → `E-ASSERT-FAILED`；**`const fn` 结果暂不能用于数组长度/重复次数**（resolve 未接；`E-UNSUPPORTED`「暂不支持的常量表达式（函数调用不是常量；长度表达式只做常量）」）；**无新诊断码（100 不变）/关键字/EBNF 规则（65 条）**；样本 G-S-36..38。
  - 测试：新 `crates/lanc/tests/const_fn.rs` **3 项**（基本 const/static/断言/运行期；嵌套 bool/浮点/读 const；9 边界负例含动态生成 40 层深度链与 2047 次调用 fuel 树）；定向 `const_fn` **3/3**；`l-frontend` **66 passed**（`grammar_contract` 4/4 含 G-S-36..38、`contract` 6/6）；precheck `checks` 363+1 ignored + 12 个 const/layout 系 = **402 passed / 1 ignored**（+ l-frontend 66 → 468/1 ignored，21 行）；`clippy` 首跑 3 个 `too_many_arguments` → 加 allow（R6 先例）→ **0**；全仓 **1404**（1399 + R11 3 + 修复 AI 277 2）。
  - 证据：`docs/l9.5/gl-11a-const-fn-2026-12-19.md`、21 §261、台账；`KNOWN_PITFALLS` P-27；设计文档 05（L229/§4.1.1/R11 行）、06/08/17/22、三环、手册 §2.7。
  - 门/孤儿：**官方门 exit 0 / 1404 passed / 0 failed / 6 ignored / 106 result 行 / 675.4s / `QUALITY GATE PASSED`**（fmt/clippy/Linux musl 过；QEMU boot smoke 1 + H1 fuzz 1）；**门后孤儿 0**；并发：修复 AI 277 于 12:51 提交 `23d1f0f`（仅测试：枚举 payload 类型边界 + `&dyn Trait`/`&dyn Fn` 调试回归；`dap 47→49`、`bin` 仍 61）；门内晚编译 dap 49 编入其 +2 → **门树 = `23d1f0f` + R11 `368bd21` = 最终树**；1404 = 1399 + R11 3 + 277 2；R11 提交只加自己 17 文件，**278 WIP（`emit.rs`/`dap.rs`/`tests/dap.rs`）未入**。
  - 提交：**`368bd21`**（feature/docs；状态提交紧随其后）；CI 推送后触发（pending；R12 回填）。**R1 CI** `50427510466` success；**R2 CI** `50429056611` success；**R3 CI** `50431475477` success；**R4 CI** `50433842462` success；**R5 CI** `50436053284` success；**R6 CI** `50438014326` success；**R7 CI** `50440025701` success；**R8 CI** `50441624129` success；**R9 CI** `50443119209` success；**R10 CI** `50444866797` success；**273 CI** `50439617482` success；**274 CI** `50441258349` success；**275 CI** `50442736254` success；**276 CI** `50444146625` success；**277 CI** `50445599110` success。
- **修复支线（均已提交，main）**：
  - 266–272 全部提交；**用户续期 130→160**，续期窗口 273 `6b914b1`、**274 `0cdb580`**（`-g` 调试类型 fn 指针/数组引用·指针；`dap 42→44`、`bin 60→61`；+3）、**275 `060b2d6`**（闭包/`&dyn`/胖引用调试类型；`dap 44→45`；+1）、**276 `44480ab`**（仅测试：`&closure`/`&&dyn` 引用 + `next` 回归；`dap 45→47`；+2）、**277 `23d1f0f`**（仅测试：枚举 payload 类型边界 + `&dyn Trait`/`&dyn Fn` 调试回归；`dap 47→49`；+2；3 个核心缺口交主线）已提交；**278 WIP（`emit.rs`/`dap.rs`/`tests/dap.rs`）进行中，不碰**。
  - Lead 另有文档/工作区提交（UI 拆分、五仓库恢复清单等：`135624a`/`d70abe2` 等），不要覆盖。
- **待修清单**：主线继续项（`const fn` 循环/赋值/长度位置、位域/const 泛型 OQ、长度里的比较·逻辑·浮点求值、字符串/非零指针初值等）留 evidence/OQ，**不写待修清单**。镜像与桌面一致（`sync-workspace -Check` 通过）。
- **当前工作树**：主线 R11 已提交（`368bd21` + 状态提交）；修复 AI 278 WIP（`emit.rs`/`dap.rs`/`tests/dap.rs`）不碰，由修复 AI 提交；R11 提交树=门树；无 worktree、无 `feature/gate-l` 分支。
- **边界**：**Gate-L 未过、无发布**；剩余 P0 = GAP-03/07/25；GAP-28 🟡 部分；诊断码 **100**。

## 二、下一步

- **主线 AI（自动下一轮）**：**R12/40**——GL-11a 收口审计/GAP-28 复核：`const fn` 扩展（循环/赋值 + fuel 续接、长度位置接 resolve；或 OQ-U-05 位域/OQ-U-06 const 泛型设计稿）；之后 P0 GAP-03/07/25 → GL-11b → GL-11c → GL-11d/GL-11f–k → GL-08/09/10/手册/契约；按台账推进。
- **修复 AI**：续期窗口 30 轮继续待修清单；只修支线，不碰主线 core。
- **Lead/用户**：合并/统一门以 GitHub 为准；对外只写“开发中 / Gate-L 未过 / 未发布”。
- **注意**：同一时间只一个全量门；发现修复 AI/Lead WIP 编译/测试不过时不要跑全量门；跑前看进程；改 `.ps1` 后保留 BOM（P-15）。

## 三、本轮（主线 R11）新增/改动文件

- 代码：`crates/l-frontend/src/{ast,parser,dump}.rs`（`FnDecl.is_const`/`const fn` 分发/打印）；`crates/l-hir/src/{hir,resolve}.rs`（`HirFn.is_const`）；`crates/l-mir/src/lower.rs`（`FnBuilder.fns`、`ConstEvalCtx`、`eval_const_call`/`eval_const_fn_body`/`eval_const_block`/`eval_const_stmt`、`Local`/`Call` 求值、eval 函数带 `fns, ctx`）。
- 测试：`crates/lanc/tests/const_fn.rs`（新，3 项）。
- 文档：`docs/l9.5/gl-11a-const-fn-2026-12-19.md`（新）、`docs/l9.5/mainline-40-rounds-2026-12-19.md`；`docs/spec/man-grammar.ebnf`（`FnItem` 改）、`docs/spec/grammar-samples.json`（G-S-36..38）；`KNOWN_PITFALLS.md` P-27；设计文档 05/06/08/17/21/22、三环、手册 §2.7（+桌面 HTML）；`HANDOFF.md`、`status/manifest.json`、`workspace/` 镜像。
