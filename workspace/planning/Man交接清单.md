# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> 当前更新：**2026-12-19 主线 40 轮 · R8/40（GL-11a 布局内建 `size_of`/`align_of`/`offset_of`）完成**：提交 **`32a4d77`**；官方门 **1389 / 438.5s / 门后孤儿 0**（含修复 AI 274 dap +2；最终树 1390）；R1–R7 CI 均 success；**诊断码 100** 不变；下一轮 R9 自动开始。40 轮台账：`docs/l9.5/mainline-40-rounds-2026-12-19.md`。HANDOFF 只保留当前（旧稿归档 `Man本地文件\HANDOFF-archive-20261219.md`）。
> 文件名：`C:\Users\20823\Desktop\Man交接清单.md`（镜像 `workspace/planning/Man交接清单.md`；已加入 `workspace/restore/workspace-manifest.json`）。
> **双 AI 协作（用户 2026-12-19；`Man语言-待修清单.md` 顶部「双 AI 简化规则」+ `AGENTS.md`）**：同仓库/同路径、**不拆 worktree、不新建交接文件**；**主线 AI 把“需要修”的功能直接写进 `Man语言-待修清单.md` 原位置**（写前抢 `C:\Users\20823\Desktop\Man本地文件\ai-write.lock` 目录锁 → 重读 → 改 → 原子写 → 释放）；修复 AI 直接读、认领、修复、删除；**主线自己继续的留 evidence**；共享文件/提交/全量门同一时间只一个 AI；禁 `git add -A`、WIP 未清零禁 `github-sync.ps1`。

## 一、当前进行到哪一步

- **主线 40 轮（用户 2026-12-19：“继续。每轮结束后自动下一轮。直接开40轮”）**：当前 **R8/40 完成**；自动下一轮 = **R9/40**。
  - **R8：布局内建**（06 §3.3.6；BI-12/13/14）：`size_of::<T>()`、`align_of::<T>()`、`offset_of(T, field)` → `usize` 编译期常量；值只走 `layout_of`/`field_by_name`；`const`/`static`/`assert`/运行期表达式可用；`const _: () = assert(size_of::<Point>() == 16)`（R7 目标形态）可写；`#[repr(packed)]`/`#[repr(align(N))]`/数组/指针/枚举/`Option` 同源；`offset_of` 仅结构体直接字段（非结构体 `E-TYPE-MISMATCH`、未知字段 `E-FIELD-UNKNOWN`）；`Format` 不可命名（`E-TYPE-UNKNOWN`）+ 守卫；未知类型 `E-TYPE-UNKNOWN`；布局断言假 `E-ASSERT-FAILED`；残缺语法 `E-PARSE-TOKEN`。**无新诊断码（100 不变）/关键字/BI 编号**；**EBNF 64→65 条**（`LayoutExpr`）+ 05 §4.1.1 同步 + 样本 G-S-31..34 + `grammar_contract` `CONTEXT_WORDS`。
  - **边界**：**数组长度/长度上下文暂不支持**（`[u8; size_of::<S>()]`、`const N = size_of::<S>(); [u8; N]` → `E-UNSUPPORTED`；resolve 期布局/前向引用待 R9）；`size_of(T)` 旧写法仍 `E-RESOLVE-UNDEFINED`；`offset_of` 不接枚举/元组/嵌套路径；位域未做。
  - 测试：新 `crates/lanc/tests/layout_builtins.rs` **3 项**（24 断言 + 运行期/static + 11 负例）；定向 `layout_builtins` **3/3**；`l-frontend` **66 passed**（`grammar_contract` 4/4、`contract` 6/6）；precheck `checks` 363+1 ignored + 9 个 const/layout 系 = **393 passed / 1 ignored**（+ l-frontend 66 → 459/1 ignored）；`clippy` **0**；全仓 **（待回填）**（1384 + R8 3 = 1387 预期）。
  - 证据：`docs/l9.5/gl-11a-layout-builtins-2026-12-19.md`、21 §258、台账；`KNOWN_PITFALLS` P-24。
  - 门/孤儿：**官方门 exit 0 / 1389 passed / 0 failed / 6 ignored / 103 result 行 / 438.5s / `QUALITY GATE PASSED`**（fmt/clippy/Linux musl 过；QEMU boot smoke 1 + H1 fuzz 1）；**门后孤儿 0**；并发：修复 AI 274 于 12:05 提交 `0cdb580`（`dap 42→44`、`bin 60→61`、`emit.rs` debug）；门内晚编译 dap 测试编入其 +2 故 1389，其 bin +1 未入；最终树（274 + R8）全仓 **1390**，由 R8 CI 验证（R9 可复跑门复核）。
  - 提交：**`32a4d77`**（feature/docs；状态提交紧随其后）；CI 推送后触发（pending；R9 回填）。**R1 CI** `50427510466` success；**R2 CI** `50429056611` success；**R3 CI** `50431475477` success；**R4 CI** `50433842462` success；**R5 CI** `50436053284` success；**R6 CI** `50438014326` success；**R7 CI** `50440025701` success；**273 CI** `50439617482` success。
- **修复支线（均已提交，main）**：
  - 266–272 全部提交；**用户续期 130→160**，续期窗口 273 `6b914b1`（DAP `next` 越过调用；`dap 41→42`、`bin 59→60`）、**274 `0cdb580`**（`-g` 调试类型 fn 指针/数组引用·指针；`dap 42→44`、`bin 60→61`；+3）已提交；续期窗口 30 轮继续待修清单。
  - Lead 另有文档/工作区提交（UI 拆分、五仓库恢复清单等：`135624a`/`d70abe2` 等），不要覆盖。
- **待修清单**：主线继续项（数组长度布局内建、字符串/非零指针初值、长度里的比较·逻辑·浮点求值、const fn/fuel/const 泛型/位域等）留 evidence，**不写待修清单**。镜像与桌面一致（`sync-workspace -Check` 通过）。
- **当前工作树**：主线 R8 已提交（`32a4d77` + 状态提交）；修复 AI 274 已提交（`0cdb580`）；工作树干净；无 worktree、无 `feature/gate-l` 分支。
- **边界**：**Gate-L 未过、无发布**；剩余 P0 = GAP-03/07/25；GAP-28 🟡 部分；诊断码 **100**。

## 二、下一步

- **主线 AI（自动下一轮）**：**R9/40**——布局内建进**数组长度/长度上下文**（`[u8; size_of::<S>()]`、`const N: usize = size_of::<S>(); [u8; N]`；解决 resolve 期布局稳定/前向引用，必要时延迟到布局稳定后求值/两遍重算）+ 寄存器布局（`#[repr(C)]`/packed/align/`offset_of`）证据与交叉验证；之后 R10 位域/const 泛型收口（设计文档无位域细则，先核对 05/06/12/D88 再定最小形态或改做收口）、R11 `const fn`/fuel、R12 GL-11a 收口审计……；按台账推进。
- **修复 AI**：续期窗口 30 轮继续待修清单（DAP 剩余、LLVM 常量物化行表回跳新发现等）；只修支线，不碰主线 core。
- **Lead/用户**：合并/统一门以 GitHub 为准；对外只写“开发中 / Gate-L 未过 / 未发布”。
- **注意**：同一时间只一个全量门；发现修复 AI/Lead WIP 编译/测试不过时不要跑全量门；跑前看进程；改 `.ps1` 后保留 BOM（P-15）。

## 三、本轮（主线 R8）新增/改动文件

- 代码：`crates/l-frontend/src/{ast,parser,dump}.rs`（`LayoutKind`/`Expr::Layout`/`LayoutExpr`/打印）；`crates/l-hir/src/{hir,resolve,check}.rs`（`HirExprKind::Layout`/类型定型/校验/长度上下文显式 `E-UNSUPPORTED`）；`crates/l-mir/src/lower.rs`（`const_layout_value`/常量求值/表达式内联）；`crates/lanc/src/audit.rs`（叶子）；`crates/l-frontend/tests/grammar_contract.rs`（`CONTEXT_WORDS`）。
- 测试：`crates/lanc/tests/layout_builtins.rs`（新，3 项）。
- 文档：`docs/l9.5/gl-11a-layout-builtins-2026-12-19.md`（新）、`docs/l9.5/mainline-40-rounds-2026-12-19.md`；`docs/spec/man-grammar.ebnf`（65 条）、`docs/spec/grammar-samples.json`（G-S-31..34）；`KNOWN_PITFALLS.md` P-24；设计文档 03/05/06/08/17/21/22、三环、手册 §2.7（+桌面 HTML）；`HANDOFF.md`、`status/manifest.json`、`workspace/` 镜像。
