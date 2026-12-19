# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> 当前更新：**2026-12-19 主线 40 轮 · R3/40（GL-11a `const` 作数组长度/重复次数）完成**：提交 **`60c7b78`**；官方门 **1365 / 522.3s / 门后孤儿 0**；R1/R2 CI 均 success；下一轮 R4 自动开始。40 轮台账：`docs/l9.5/mainline-40-rounds-2026-12-19.md`。HANDOFF 只保留当前（旧稿归档 `Man本地文件\HANDOFF-archive-20261219.md`）。
> 文件名：`C:\Users\20823\Desktop\Man交接清单.md`（镜像 `workspace/planning/Man交接清单.md`；已加入 `workspace/restore/workspace-manifest.json`）。
> **双 AI 协作（用户 2026-12-19；`Man语言-待修清单.md` 顶部「双 AI 简化规则」+ `AGENTS.md`）**：同仓库/同路径、**不拆 worktree、不新建交接文件**；**主线 AI 把“需要修”的功能直接写进 `Man语言-待修清单.md` 原位置**（写前抢 `C:\Users\20823\Desktop\Man本地文件\ai-write.lock` 目录锁 → 重读 → 改 → 原子写 → 释放）；修复 AI 直接读、认领、修复、删除；**主线自己继续的留 evidence**；共享文件/提交/全量门同一时间只一个 AI；禁 `git add -A`、WIP 未清零禁 `github-sync.ps1`。

## 一、当前进行到哪一步

- **主线 40 轮（用户 2026-12-19：“继续。每轮结束后自动下一轮。直接开40轮”）**：当前 **R3/40 完成**；自动下一轮 = **R4/40**。
  - **R3：`const` 作数组长度 `[T; N]` 与重复次数 `[v; N]`**：长度/次数位置 = 整数字面量或**顶层 `const` 名**；覆盖局部/参数/返回/结构体字段/嵌套数组/`static`；const 初值在 **resolve 提前求值**（整数常量表达式：常量引用链/一元 `-`/`!`/`+ - * / % & | ^ << >>`/`as` 整数与 bool·char→整数；与 l-mir 共用 `l_types::const_eval` 整数语义）；未定义→`E-RESOLVE-UNDEFINED`、非整数/负值→`E-TYPE-MISMATCH`、循环/溢出/除零/移位/不支持初值→`E-UNSUPPORTED`；结构体字段前向引用 const 可用；**长度位置表达式（`[u8; N+1]`）与库常量留 R4**。
  - 测试：新 `crates/lanc/tests/const_array_len.rs` **3 项**（含 17 负例）；`l-types::const_eval` 2 单测；`grammar_contract` 4/4；定向回归 **383 passed / 0 failed / 1 ignored**；全仓 **1358→1365**（修复 AI 269 dap/bin +2；R3 3 + l-types 2；官方门确认）。
  - 证据：`docs/l9.5/gl-11a-const-array-len-2026-12-19.md`、21 §253、台账；`KNOWN_PITFALLS.md` P-20；EBNF/样本 G-S-27..29/05 §4.1.1 同步。
  - 门/孤儿：**官方门 exit 0 / 1365 passed / 0 failed / 6 ignored / 98 result 行 / 522.3s / `QUALITY GATE PASSED`**（fmt/clippy/Linux musl 过；QEMU boot smoke 1 + H1 fuzz 1）；**门后孤儿 0**。首跑 10:12 失败（22.9s）因修复 AI 269 WIP `dap.rs` 测试编译错（非 R3）；269 提交 `b345a57` 后重跑全绿。
  - 提交：**`60c7b78`**（feature/docs；状态提交紧随其后）；CI 推送后触发（pending；R4 回填）。**R1 CI** `50427510466` success；**R2 CI** `50429056611` success（release `50429056642` success）。
- **修复支线（均已提交，main）**：
  - 266 `94f56a6`、267 `d1e5128`、268 `da28892`、**269 `b345a57`**（DAP 固定数组 >32 字段/下标：evaluate 任意合法下标；展开补 32+ 至 128；`dap 36→37`、`bin 57→58`；`1358→1360`）。
  - 修复 AI 下一轮继续待修（DAP 剩余、`lanc test` 剩余、Vec/String 小缺口等；270–272 剩余额度）。
- **待修清单**：主线继续项（长度位置表达式/嵌套聚合读/枚举/字符串/非零指针/const fn/fuel/const 泛型/位域/编译期断言）留 evidence，**不写待修清单**。镜像与桌面一致（`sync-workspace -Check` 通过）。
- **当前工作树**：主线 R3 已提交（`60c7b78` + 状态提交）；工作树干净；无 worktree、无 `feature/gate-l` 分支。
- **边界**：**Gate-L 未过、无发布**；剩余 P0 = GAP-03/07/25；GAP-28 🟡 部分。

## 二、下一步

- **主线 AI（自动下一轮）**：**R4/40**——长度位置常量表达式（`[T; N + 1]`、`[T; 1 << 4]`、`[v; LEN * 2]`：parser 的 type/repeat 入口接表达式；resolve 复用 R3 的 `eval_len_value`/`eval_const_len_name`；补表达式边界/嵌套/诊断）；之后 R5 嵌套聚合 `const` 读取、R6 枚举常量、R7 编译期断言……；按台账 40 轮计划推进（GL-11a 收尾 → P0 GAP-03/07/25 → GL-11b → GL-11c → GL-11d/GL-11f–k → GL-08/09/10/手册/契约）。
- **修复 AI**：继续待修清单（DAP 剩余、`lanc test` 剩余、Vec/String 小缺口、rpm/CI/§18.8 等）；只修支线，不碰主线 core。
- **Lead/用户**：合并/统一门以 GitHub 为准；对外只写“开发中 / Gate-L 未过 / 未发布”。
- **注意**：同一时间只一个全量门；跑前看进程（修复 AI 可能在构建/定向测试）；发现对方 WIP 编译不过时不要跑全量门（等其提交）。

## 三、本轮（主线 R3）新增/改动文件

- 代码：`crates/l-types/src/const_eval.rs`（新，共享整数常量求值）；`l-types/src/lib.rs`；`l-frontend/src/{ast,dump,parser}.rs`（`ConstArg`；`[T; N]`/`[v; N]` 接受 const 名）；`l-hir/src/resolve.rs`（`const_asts`/`resolve_const_arg_len`/`eval_len_value`/`infer_len_ty`）；`l-mir/src/lower.rs`（R1 整数 helper 委托共享实现）；`lanc/src/doc.rs`。
- 测试：`crates/lanc/tests/const_array_len.rs`（新，3 项）；`l-types::const_eval` 2 单测；`grammar-samples.json` G-S-27..29。
- 文档：`docs/l9.5/gl-11a-const-array-len-2026-12-19.md`（新）、`docs/l9.5/mainline-40-rounds-2026-12-19.md`、`docs/l9.5/gl-11a-const-eval-ops-2026-12-19.md`、`docs/l9.5/gl-11a-const-eval-float-cast-2026-12-19.md`、`KNOWN_PITFALLS.md` P-20、`docs/spec/man-grammar.ebnf`、`docs/spec/grammar-samples.json`、设计文档 05/06/08/17/19/20/21/22、三环、手册 §2.7（+桌面 HTML）；`HANDOFF.md`、`status/manifest.json`、`workspace/` 镜像。
- 修复 AI 本时段：269 `b345a57`（不属本轮主线文件）。
