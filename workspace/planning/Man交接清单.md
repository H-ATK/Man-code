# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> 当前更新：**2026-12-19（双 AI · 简化规则：同仓库/同路径、不拆 worktree）**：HEAD **`0fbf140`**；主线 **GL-11a 首刀 `0695dfe`** + 修复 **264 `cb0adee` / 265 `9f90d78`**；**合并后全量 1343 通过（CI `d1c2f3d` Windows Tests 绿）**；修复 AI **266 WIP**（GL-11a 首刀遗留 3 项；未提交）。HANDOFF 已按新稿覆盖（旧稿归档 `Man本地文件\HANDOFF-archive-20261219.md`）。
> 文件名：`C:\Users\20823\Desktop\Man交接清单.md`（镜像 `workspace/planning/Man交接清单.md`；已加入 `workspace/restore/workspace-manifest.json`）。
> **双 AI 协作（用户 2026-12-19；`Man语言-待修清单.md` 顶部「双 AI 简化规则」+ `AGENTS.md`）**：同仓库/同路径、**不拆 worktree、不新建交接文件**；**主线 AI 把“需要修”的功能直接写进 `Man语言-待修清单.md` 原位置**（写前抢 `C:\Users\20823\Desktop\Man本地文件\ai-write.lock` 目录锁 → 重读 → 改 → 原子写 → 释放）；修复 AI 直接读、认领、修复、删除；**主线自己继续的留 evidence**；共享文件/提交/全量门同一时间只一个 AI；禁 `git add -A`、WIP 未清零禁 `github-sync.ps1`。

## 一、当前进行到哪一步

- **主线 GL-11a 首刀（`0695dfe`，已 push；已合入 main）**：
  - `const` 可读：标量（整数/浮点/`bool`/`char`）+ **单层聚合**（元素/字段为标量的数组/结构体）；嵌套聚合读 `E-UNSUPPORTED`；`LibConst` 仍无类型。
  - `static`/`static mut` 聚合初始化：数组字面量、`[v; N]`（非零也支持；全零仍 `zeroinitializer`）、结构体构造 `S(..)`、嵌套、`const` 引用、零值；`GlobalInit` 扩为 `Zero/Int/Bool/Char/Float/Aggregate`；codegen `global_init_text`。
  - 类型检查：`static` 初值按声明类型检查（`static X: i64 = true` → `E-TYPE-MISMATCH`）；`Repeat` 按期望数组元素落位；`const` 读返回声明类型。
  - 有限常量求值器：字面量、`const` 引用（循环引用检测/前向引用）、数组字面量、`[v; N]`、结构体构造（可嵌套）；算术/位运算/负号/类型转换/函数调用/枚举/字符串/静态地址 → `E-UNSUPPORTED`。
  - 测试：新 `crates/lanc/tests/const_static.rs` **6 项**；`checks` 363 不变；诊断码 **99** 不变；无新关键字/属性/BI/EBNF。
  - 文档：05 §3.4、08 §5.7/7.7/8.2/8.3/9、17 §3.7.1、22 GAP-28（⬜→🟡 部分）、21 §250、三环 GL-11a、手册 §2.7（+桌面 HTML 重建）、AGENTS、KNOWN_PITFALLS P-18（第 264 轮缓解）；证据 `docs/l9.5/gl-11a-const-static-2026-12-19.md`。
  - 验证：`const_static` 6/6；隔离 `cargo test --workspace` **1340 passed / 0 failed / 6 ignored**；**官方门（隔离 target/TEMP、串行）exit 0 / 1342 passed / 0 failed / 6 ignored / 94 result 行 / 414.1s / `QUALITY GATE PASSED`**；QEMU boot smoke 1 + H1 fuzz 1；**门后孤儿 0**；**CI `0695dfe` run `50421074068` success（Windows Tests 00:53:42→00:58:47Z + Ubuntu 绿）**；release `50421074010` success。
- **修复支线（已在 main）**：**264 `cb0adee`**（`crates/manc/tests/{audit,cli}.rs` `run_built` 静默空输出重试 ≤5×200ms → P-18 缓解；`cargo test -p manc` 58 项；待修清单过期条目清理；证据 `docs/l6/repair-264-manc-ci-flaky-and-list-cleanup-2026-12-19.md`）；**265 `9f90d78`**（`lanc test --retry <N>` 1..=20；`test_cmd` 18→19；证据 `docs/l6/repair-265-lanc-test-retry-2026-12-19.md`）。修复 AI 未跑全量门（协作规则），主线/Lead 收口。
- **修复 AI 266 WIP（未提交；主线未触碰）**：正在修 §3.2「GL-11a 首刀遗留」3 项——`crates/l-hir/src/check.rs`、`crates/l-mir/src/lower.rs`、新 `crates/lanc/tests/const_static_repair.rs`、新 `docs/l6/repair-266-gl11a-const-static-leftovers-2026-12-19.md`。
- **合并后验证**：`9f90d78` 合入主线后（`feature/gate-l` 已合并回 `main`、worktree 已删）本地定向 `test_cmd` **19/19** + `const_static` **6/6** + `cargo fmt --all -- --check` 0；**本地合并后全量门未重跑**；**合并后全量 1343 通过（已确认，2026-12-19 09:2x 核对）**：合并提交 `d1c2f3d` 的 CI run `50423102495` **completed/success**（Windows `Tests` step success 01:11:27Z→01:17:12Z + Ubuntu success；1343 = 合并前官方门 1342 + 265 新增 `test_cmd` 1 项，本地 `test_cmd` 19/19 已验）；`0fbf140`（审计文档）CI `50423489862`：Ubuntu success、Windows Tests success（run 收尾中）。
- **待修清单**：**GL-11a 需修复项已直接写入 `Man语言-待修清单.md` §3.2「GL-11a 首刀遗留」**（二元/一元字面量期望类型传播；`infer` 返回 `None` 时 `expect` 跳过；未读 `const` 初值不校验）→ 修复 AI 可认领；**主线自己继续项留在 `docs/l9.5/gl-11a-const-static-2026-12-19.md` §6.2**（不算待修）。镜像 `workspace/planning/Man语言-待修清单.md` 同步。

## 二、下一步

- **主线 AI（回原目录 `Man语言开发` 继续）**：合并后 CI 已确认（`d1c2f3d` Windows Tests 绿 → 合并后全量 **1343** 通过）；本地合并后全量门未重跑（如需可补）。下一步：GL-11a 主线继续项（evidence §6.2：算术/位运算/负号/类型转换/比较常量表达式、`const` 数组长度、嵌套聚合 `const` 读、枚举/字符串/非零指针/函数指针初值、`LibConst`、`const fn`/fuel/常量折叠/const 泛型/位域/编译期断言/受限编译期代码生成/预算）；或按规则优先级转 P0 GAP-03/07/25 → GL-11b/c/d → GL-08/09/10。**注意**：修复 AI 266 正在改 `check.rs`/`lower.rs`，避免并发改同文件。
- **修复 AI**：当前 WIP 正在修 §3.2「GL-11a 首刀遗留」3 项（`check.rs`/`lower.rs` + 新 `const_static_repair.rs` + `docs/l6/repair-266-...`，未提交）；完成后继续旧待修项（DAP/`lanc test`/Vec/String 小缺口等）。
- **Lead/用户**：合并后 CI 已确认；等修复 AI 266 提交后统一更新状态/交接；对外只写“开发中 / Gate-L 未过 / 未发布”。
- **边界**：**Gate-L 未过、无发布**；剩余 P0 = GAP-03/07/25；GAP-28 🟡 部分；自动轮次仍停在第 263 轮（121/130），不自动下一轮。

## 三、本轮新增/改动文件

- 主线代码：`crates/l-hir/src/check.rs`、`crates/l-mir/src/{mir,lower}.rs`、`crates/l-codegen-llvm/src/emit.rs`、`crates/lanc/tests/const_static.rs`（新）。
- 主线文档/状态：`docs/l9.5/gl-11a-const-static-2026-12-19.md`、`docs/manual/00-零基础教程.md`（+桌面 HTML）、`AGENTS.md`、`HANDOFF.md`、`KNOWN_PITFALLS.md`、`status/manifest.json`、`workspace/` 镜像（05/08/17/19/21/22、三环、交接清单、待修清单）、桌面设计文档 05/08/17/21/22、三环、交接清单、待修清单；`docs/l6/repair-265-lanc-test-retry-2026-12-19.md`（修复 AI）。
- 修复 AI：`crates/manc/tests/{audit,cli}.rs`、`crates/lanc/src/{test_runner,cli}.rs`、`crates/lanc/tests/test_cmd.rs`、`docs/l6/repair-264-*`/`repair-265-*`、`workspace/planning/Man语言-待修清单.md`（+ 桌面 `Man语言-待修清单.md`）；**266 WIP 未提交**（`check.rs`/`lower.rs`/`const_static_repair.rs`/`docs/l6/repair-266-*`）。
- **2026-12-19 HANDOFF 重写**：旧稿归档 `C:\Users\20823\Desktop\Man本地文件\HANDOFF-archive-20261219.md`；`HANDOFF.md` 只保留当前；同步 `workspace/planning/Man交接清单.md`、`status/manifest.json`、`docs/l9.5/gl-11a-const-static-2026-12-19.md`、`workspace/design/language/21-实测记录（第5轮）.md` 的 CI/1343 记录。
