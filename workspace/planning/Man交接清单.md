# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> 当前更新：**2026-12-19 主线 40 轮 · R13/40（修复 277 交主线缺口①② + GL-11a 收口审计）完成**：提交 **`741970f`**；官方门 **1409 / 533.9s / 门后孤儿 0**；R1–R12、273–279 CI 均 success（280/R13 核对/回填）；**诊断码 100** 不变；下一轮 R14（P0 GAP-03 第一刀）自动开始。40 轮台账：`docs/l9.5/mainline-40-rounds-2026-12-19.md`。HANDOFF 只保留当前（旧稿归档 `Man本地文件\HANDOFF-archive-20261219.md`）。
> 文件名：`C:\Users\20823\Desktop\Man交接清单.md`（镜像 `workspace/planning/Man交接清单.md`；已加入 `workspace/restore/workspace-manifest.json`）。
> **双 AI 协作（用户 2026-12-19；`Man语言-待修清单.md` 顶部「双 AI 简化规则」+ `AGENTS.md`）**：同仓库/同路径、**不拆 worktree、不新建交接文件**；**主线 AI 把“需要修”的功能直接写进 `Man语言-待修清单.md` 原位置**（写前抢 `C:\Users\20823\Desktop\Man本地文件\ai-write.lock` 目录锁 → 重读 → 改 → 原子写 → 释放）；修复 AI 直接读、认领、修复、删除；**主线自己继续的留 evidence**；共享文件/提交/全量门同一时间只一个 AI；禁 `git add -A`、WIP 未清零禁 `github-sync.ps1`。

## 一、当前进行到哪一步

- **主线 40 轮（用户 2026-12-19：“继续。每轮结束后自动下一轮。直接开40轮”）**：当前 **R13/40 完成**；自动下一轮 = **R14/40**（P0 GAP-03 第一刀）。
  - **R13：修复 277 交主线缺口①、② + GL-11a 收口审计**：
    - ① `&dyn Trait` 字段/枚举 payload（含 `Option<&dyn Op>`）曾 `E-TYPE-UNKNOWN：找不到 trait`：`run()` 里 `resolve_traits` 前移到 **predeclare 之后、填字段之前**（`crates/l-hir/src/resolve.rs`；trait 声明可后置）；`struct Holder { op: &dyn Op }`、`enum E { A(&dyn Op), B }`、`enum EO { O(Option<&dyn Op>), N }`、`struct NamedHolder { n: &dyn Named }` 可编译/运行；`h.op.run(1)`/`match E::A(op)`/`Option` payload 解包正常。
    - ② `Vec<&dyn Trait>` 的 `v[0].run(1)` 误报 `E-DOUBLE-DROP`：MIR 证据 `Callee::Dyn` **arg0 是接收者 data 指针**（借用），move_check 旧逻辑当 owned move → 根 `v` 标 moved → 函数末 `drop(v)` 假阳性；**修 move_check：`Callee::Dyn` arg0 仅 `check_operand`，其余实参仍 owned move**（`crates/l-borrow/src/move_check.rs`）；`Vec<&dyn Op>` 元素方法调用/`let r = v[0]`/`vec_len(v)` 正常；真 `drop(s); drop(s)` 仍 `E-DOUBLE-DROP`。
    - ③ `&dyn Fn` 字段/索引调用 `hh.cb(2)`/`vh[0](2)` 保持 `E-RESOLVE-NOT-CALLABLE`（先 `let cb = …`；`&fn_ptr as &dyn Fn` 按设计拒绝）——**调用语法边界，不改**。
  - **GL-11a 收口审计（R13 后）**：✅ const 读取/运算/浮点/`as`/静态聚合/枚举/数组长度/断言/布局内建/寄存器布局/内建泛型/`const fn`（含循环/赋值）；⬜ 位域（**OQ-U-05** 待设计）、const 泛型（**OQ-U-06** 待设计/依赖 GL-04b）、`const fn` 长度位置/for-each/递归、字符串/非零指针静态初值、长度位置比较/逻辑/浮点求值；**GAP-28 仍 🟡；Gate-L 未过、无发布**；R14 起按台账进入 P0 GAP-03（R14–R17）。
  - 测试：新 `crates/lanc/tests/dyn_storage.rs` **3 项**（字段/payload/前向 trait；`Vec<&dyn Trait>` 元素方法调用；真 double drop 仍拒）；定向 3/3；`l-borrow` 6/6；precheck（196.8s）：`l-frontend` 66、`l-hir`+`l-borrow` 全过、`checks` 363+1 ignored + 13 个 const/layout/dyn 系 = 404/1 ignored、clippy 0（合计 613/1 ignored，39 行）；全仓 **1409**（1406 + 3）。
  - 证据：`docs/l9.5/gl-11a-dyn-storage-2026-12-19.md`、21 §263、台账；`KNOWN_PITFALLS` P-29；设计文档 06/17/22、三环、手册 §8.2；R11/R12 证据保留。
  - 门/孤儿：**官方门 exit 0 / 1409 passed / 0 failed / 6 ignored / 107 result 行 / 533.9s / `QUALITY GATE PASSED`**（fmt/clippy/Linux musl 过；QEMU boot smoke 1 + H1 fuzz 1）；**门后孤儿 0**；窗口：门启动于 `8248aca`；门中 Lead `f6eaf1d` + 修复 AI 280 `7f62954`（验收/待修文档，无代码/测试）→ R13 `741970f` 在其上、代码/测试树一致；1409 = 1406 + `dyn_storage` 3；`dap 49`、`bin 62` 不变。
  - 提交：**`741970f`**（feature/docs；9 文件 +267/−15；状态提交紧随其后）；CI 推送后触发（pending；R14 回填）。**R1 CI** `50427510466` success；**R2 CI** `50429056611` success；**R3 CI** `50431475477` success；**R4 CI** `50433842462` success；**R5 CI** `50436053284` success；**R6 CI** `50438014326` success；**R7 CI** `50440025701` success；**R8 CI** `50441624129` success；**R9 CI** `50443119209` success；**R10 CI** `50444866797` success；**R11 CI** `50446948545` success；**R12 CI** `50448743495` success；**273–278 CI** 全 success；**279 CI** `50448592567`/`50448348753` success；**280 CI** `50450107999`（in_progress；R14 核对）。
- **修复支线（均已提交，main）**：
  - 266–272 全部提交；**用户续期 130→160**，续期窗口 273 `6b914b1`、274 `0cdb580`、275 `060b2d6`、276 `44480ab`、277 `23d1f0f`（仅测试；`dap 47→49`；3 个核心缺口交主线）、278 `b6a384e`（`&dyn Trait` 具体 trait 名；`dap 49`、`bin 61→62`）、**279 `47c70f1`/`f947c0c`**（CI arm64 + 证据/待修；仅 CI/文档）、**280 `7f62954`**（§18.8 安装验收复核；仅验收/待修文档）已提交。
  - Lead 另有编辑器/工作区文档提交（`ea69e0e`/`8248aca` 等），不要覆盖。
- **待修清单**：R13 后 277 交主线缺口①②已修（清单已标 `[x]` + R13 `741970f`；修复 AI 下一轮核对删除）、③为调用语法边界；镜像与桌面一致（`sync-workspace -Check` 通过）。
- **当前工作树**：主线 R13 已提交（`741970f` + 状态提交）；修复 AI 280 已提交；Lead AGENTS/workspace 文档 WIP 未入（不碰）；无 worktree、无 `feature/gate-l` 分支。
- **边界**：**Gate-L 未过、无发布**；剩余 P0 = GAP-03/07/25；GAP-28 🟡 部分；诊断码 **100**。

## 二、下一步

- **主线 AI（自动下一轮）**：**R14/40**——P0 **GAP-03 第一刀**（线程/SpinLock/Mutex/Once/SMP/litmus；先核对 23 章/17 章/22 章现状与既有 `tests/atomics.rs`/`isr_*`/`shared.rs` 等，找剩余可验证缺口；不猜未定案设计）；之后 GAP-07 → GAP-25 → GL-11b/c/d → GL-11f–k → GL-08/09/10/手册/契约；GL-11a 剩余（位域 OQ-U-05、const 泛型 OQ-U-06、`const fn` 长度位置）按 OQ 设计稿推进；按台账推进。
- **修复 AI**：续期窗口 30 轮继续待修清单；只修支线，不碰主线 core。
- **Lead/用户**：合并/统一门以 GitHub 为准；对外只写“开发中 / Gate-L 未过 / 未发布”。
- **注意**：同一时间只一个全量门；发现修复 AI/Lead WIP 编译/测试不过时不要跑全量门；跑前看进程；改 `.ps1` 后保留 BOM（P-15）。

## 三、本轮（主线 R13）新增/改动文件

- 代码：`crates/l-hir/src/resolve.rs`（`resolve_traits` 前移到 predeclare 后、填字段前；注释说明）；`crates/l-borrow/src/move_check.rs`（`Rvalue::Call`：`Callee::Dyn` arg0 不标 owned move，其余实参仍 move）。
- 测试：`crates/lanc/tests/dyn_storage.rs`（新，3 项）。
- 文档：`docs/l9.5/gl-11a-dyn-storage-2026-12-19.md`（新）、`docs/l9.5/mainline-40-rounds-2026-12-19.md`；`KNOWN_PITFALLS.md` P-29；设计文档 06/17/21/22、三环、手册 §8.2（+桌面 HTML）；`HANDOFF.md`、`status/manifest.json`、`workspace/` 镜像、待修清单（277 ①② 标已修/③边界）。
