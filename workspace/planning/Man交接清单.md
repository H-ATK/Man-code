# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> 当前更新：**2026-12-19 主线 40 轮 · R14/40（P0 GAP-03 第一刀：字段级/部分 move）完成**：提交 **`8555a55`**；官方门 **1413 / 518.4s / 门后孤儿 0**；R1–R13、273–281 CI 均 success；**诊断码 100** 不变；下一轮 R15（P0 GAP-03 第二刀）自动开始。40 轮台账：`docs/l9.5/mainline-40-rounds-2026-12-19.md`。HANDOFF 只保留当前（旧稿归档 `Man本地文件\HANDOFF-archive-20261219.md`）。
> 文件名：`C:\Users\20823\Desktop\Man交接清单.md`（镜像 `workspace/planning/Man交接清单.md`；已加入 `workspace/restore/workspace-manifest.json`）。
> **双 AI 协作（用户 2026-12-19；`Man语言-待修清单.md` 顶部「双 AI 简化规则」+ `AGENTS.md`）**：同仓库/同路径、**不拆 worktree、不新建交接文件**；**主线 AI 把“需要修”的功能直接写进 `Man语言-待修清单.md` 原位置**（写前抢 `C:\Users\20823\Desktop\Man本地文件\ai-write.lock` 目录锁 → 重读 → 改 → 原子写 → 释放）；修复 AI 直接读、认领、修复、删除；**主线自己继续的留 evidence**；共享文件/提交/全量门同一时间只一个 AI；禁 `git add -A`、WIP 未清零禁 `github-sync.ps1`。

## 一、当前进行到哪一步

- **主线 40 轮（用户 2026-12-19：“继续。每轮结束后自动下一轮。直接开40轮”）**：当前 **R14/40 完成**；自动下一轮 = **R15/40**（P0 GAP-03 第二刀）。
  - **R14：P0 GAP-03 第一刀——字段级 / 部分 move**（`crates/l-mir/src/lower.rs` + `crates/l-borrow/src/move_check.rs`）：
    - R14 前 moved/dropped 只跟踪局部根：`let a = p.s` 把整根 `p` 标 moved → 作用域末跳过 drop → **剩余字段泄漏**；`let a = p.s; let b = p.x` 误报 `E-USE-AFTER-MOVE`；`take(p.s)`/聚合同；`takei(p.n)`（Copy 字段）按根 needs_drop 误搬根。
    - R14：键改 **(局部根 + 字段路径)**（空=整根；非 Field 投影退化根）；**字段可独立移走**：`let a = p.s`、`return p.s`、`take(p.s)`、`H(p.s)`/`[p.s]`、`vec_push(v, p.s)`、块尾 `p.s`；作用域末 **整根移走→不 Drop；部分→只 Drop 剩余字段（逆声明序、嵌套递归）；未移→整根 Drop**；**字段可重初始化**（`let mut p; let a = p.s; p.s = string_new(); ...`）；`p.s = q.t`（同根不同字段）按路径比较；Copy 字段按值调用不搬根。
    - 边界（既有码，无新码）：同字段两次/移后使用/部分后整体 move·drop → `E-USE-AFTER-MOVE`；显式重复 drop → `E-DOUBLE-DROP`；显式 `drop(p.s)` 仍 `E-DROP-REF`（v1 边界）；`Index`/`Deref` 退化根；**条件分支部分 move 与根级 move 同为流不敏感**（假分支泄漏该字段——既有同类限制）；泛型 move/`Vec` 元素级 move/Drop trait 未做。
    - MIR 实证：`let p=Pair(...); let a=p.s; drop(a);` → `_4=_1.s; drop(_4); drop(_1.x)`（不再整根跳过/Drop）；嵌套 `let x=o.i.a; drop(x);` → `drop(_6.z); drop(_6.i.b)`；两字段移走 → 无 `drop(_1)`；重初始化 → `_1.s = string_new(); drop(_4); drop(_5); drop(_1.x)`；`take(r.s)` → `drop(_15.x)`；`takei(m.n)` → `drop(_19)`。
  - **GAP-03 仍 🟡**：R14 只关「字段级 move」；剩余：线程/`SpinLock`/`Mutex`/`Once`/SMP/litmus/happens-before 借用/可睡 Mutex/优先级/锁序/非 x86 ISR；**Gate-L 未过、无发布**；R15 起继续 P0 GAP-03。
  - 测试：新 `crates/lanc/tests/field_moves.rs` **3 项**（部分 move MIR 剩余 Drop + 嵌套；独立字段/重初始化/按值调用/Copy 字段；7 边界负例）；定向 3/3；`l-borrow` 6/6；precheck（192.2s）`l-frontend` 66、`l-hir`+`l-borrow` 全过、`checks` + 15 个 const/layout/dyn/field 系 = 407/1 ignored、clippy 0（合计 616/1 ignored，40 行）；全仓 **1413**（1409 + 3 + 281 dap +1）。
  - 证据：`docs/l9.5/gap-03-field-moves-2026-12-19.md`、21 §264、台账；`KNOWN_PITFALLS` P-30；设计文档 13/17/22、三环、手册 §7.3；R12/R13 证据保留。
  - 门/孤儿：**官方门 exit 0 / 1413 passed / 0 failed / 6 ignored / 108 result 行 / 518.4s / `QUALITY GATE PASSED`**（fmt/clippy/Linux musl 过；QEMU boot smoke 1 + H1 fuzz 1）；**门后孤儿 0**；窗口：门启动于 `99c4cf3`；门中修复 AI 281 `08c5659`（仅测试：`dap 49→50`，+1）与 Lead 文档 `ac7a3a5`/`ff9fa60`/`7ae0bde`/`4003381` → R14 `8555a55` 在其上、代码/测试树一致；1413 = 1409 + `field_moves` 3 + 281 `dap` 1。
  - 提交：**`8555a55`**（feature/docs；9 文件 +581/−123；状态提交紧随其后）；CI 推送后触发（pending；R15 回填）。**R1–R13 CI** 全 success；**273–281 CI** 全 success（281 `50451341216`）；**R14 CI** 推送后触发（pending）。
- **修复支线（均已提交，main）**：266–272 全部提交；**用户续期 130→160**，273 `6b914b1`、274 `0cdb580`、275 `060b2d6`、276 `44480ab`、277 `23d1f0f`（仅测试；`dap 47→49`；3 个核心缺口交主线）、278 `b6a384e`、**279 `47c70f1`/`f947c0c`**（CI arm64）、**280 `7f62954`**（§18.8 安装验收复核；仅验收/待修文档）、**281 `08c5659`**（核对 R13 DAP 表现；`dap 49→50`；仅测试；核对删除 277 条）已提交；282 WIP 观察中，不碰。Lead 另有编辑器/驱动库/规划文档提交（`fcb42ce`/`99c4cf3`/`ac7a3a5`/`ff9fa60`/`7ae0bde`/`4003381` 等），不要覆盖。
- **待修清单**：277 条已由修复 AI 281 核对删除（R13 修复）；镜像与桌面一致（`sync-workspace -Check` 通过）；R14 无新增待修项（字段级 move 是主线继续项，已留 evidence）。
- **当前工作树**：主线 R14 已提交（`8555a55` + 状态提交）；修复 AI 281 已提交；282 WIP 观察中；无 worktree、无 `feature/gate-l` 分支。
- **边界**：**Gate-L 未过、无发布**；剩余 P0 = GAP-03/07/25；GAP-28 🟡 部分；诊断码 **100**。

## 二、下一步

- **主线 AI（自动下一轮）**：**R15/40**——**P0 GAP-03 第二刀**（按台账 R15–R17：线程/`SpinLock`/`Mutex`/`Once`/SMP/litmus/happens-before 借用/可睡 Mutex/优先级/锁序/非 x86 ISR；先核 23 章 §4.4/§4.5/§4.6 与现有 `E-ISR-*`/`CriticalSection`/`Shared` 实现，选可验证缺口；`SpinLock`/`Once`/线程 API 需泛型或未定案形状时先出设计/OQ，不猜）；条件分支部分 move 流敏感、`Vec` 元素级 move、泛型 move 留后续；GL-11a 剩余（位域 OQ-U-05、const 泛型 OQ-U-06、`const fn` 长度位置）留 evidence/OQ；之后 GAP-07 → GAP-25 → GL-11b/c/d → GL-11f–k → GL-08/09/10/手册/契约；按台账推进。
- **修复 AI**：续期窗口 30 轮继续待修清单；只修支线，不碰主线 core。
- **Lead/用户**：合并/统一门以 GitHub 为准；对外只写“开发中 / Gate-L 未过 / 未发布”。
- **注意**：同一时间只一个全量门；发现修复 AI/Lead WIP 编译/测试不过时不要跑全量门；跑前看进程；改 `.ps1` 后保留 BOM（P-15）。

## 三、本轮（主线 R14）新增/改动文件

- 代码：`crates/l-mir/src/lower.rs`（`moved` 路径键；`move_key`/`mark_place_moved`/`mark_local_moved`/`unmark_place`/`emit_remaining_drops`/`emit_field_drops`；release 两处、聚合/调用/let/assign/return/尾部/vec_free/string_free/drop/ret_slot/match 臂）；`crates/l-borrow/src/move_check.rs`（`dropped` 路径键；`place_key`/`paths_overlap`/`is_moved`/`check_moved`/`mark_place_moved`/`unmark_place`/`operand_place`/`owned_operand_place`；Drop 祖先/子孙分支、Assign 字段重初始化、Call/Aggregate/VecPush/VecSet/VecInsert 路径化；StorageDead 清根；`cloned()`）。
- 测试：`crates/lanc/tests/field_moves.rs`（新，3 项）。
- 文档：`docs/l9.5/gap-03-field-moves-2026-12-19.md`（新）、`docs/l9.5/mainline-40-rounds-2026-12-19.md`；`KNOWN_PITFALLS.md` P-30；设计文档 13/17/21/22、三环；`HANDOFF.md`、`status/manifest.json`、`workspace/` 镜像。
