# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> **位置（2026-12-19）**：本清单在 `Man语言开发\规划清单\Man交接清单.md`；旧 Desktop 根路径与 `workspace/planning` 镜像已失效。设计文档在 `Man语言开发\设计文档\`；`workspace/` 只留恢复清单/脚本/README；恢复时随项目仓 clone。
> **战略（ED-54..ED-59，2026-12-19）**：全栈自持+开源开放 → 全栈产品线全部开发完、初具雏形且稳定后 → BOMB-01 全栈炸弹 → 野蛮生长；**Man System（系统版）+ Man-App（应用版，Pure 系统应用）双版本**；保留 MIT/不锁定、Gate-L→Gate-E→Gate-S 开工前置（Gate 压缩执行）、安全红线、ED-53 顺序；见 `规划清单\全栈炸弹首发与野蛮生长.md`、`BOMB-01全栈首发清单.md`、`Man-App应用版路线.md`。**Gate-L 仍未过、无发布**。
> 当前更新：**2026-12-19 主线 40 轮 · R24/40（GL-11b NLL 收尾——驱动风格借用回归 + 引用绑定重赋值修复）完成**：提交 **`8274bd9`**（+状态提交）；官方门 **1435 / 779.8s / 门后孤儿 0**；R1–R23、273–289 系列 CI 均 success（R23 `f15f7eb` ci `50471690003`/release `50471690075` success；289 `8162577` ci `50472454555`/release `50472454576` success；290 `a3ed0f0` in_progress；R24 CI pending）；**诊断码 100** 不变；测试 **1435**（1434 + 修复 AI 289 dap 1）；下一轮 R25（转 GL-11c `Box`/`HashMap`/std/async 最小切片；或 GAP-07/GAP-25/GL-11a 剩余）自动开始。40 轮台账：`docs/l9.5/mainline-40-rounds-2026-12-19.md`。
> 文件名：`C:\Users\20823\Desktop\Man语言开发\规划清单\Man交接清单.md`（已入项目仓；无 workspace 镜像；已列入 `workspace/restore/workspace-manifest.json` 检查）。
> **双 AI 协作（用户 2026-12-19；`规划清单\Man语言-待修清单.md` 顶部「双 AI 简化规则」+ `AGENTS.md`）**：同仓库/同路径、**不拆 worktree、不新建交接文件**；**主线 AI 把“需要修”的功能直接写进 `规划清单\Man语言-待修清单.md` 原位置**（写前抢 `C:\Users\20823\Desktop\Man本地文件\ai-write.lock` 目录锁 → 重读 → 改 → 原子写 → 释放）；修复 AI 直接读、认领、修复、删除；**主线自己继续的留 evidence**；共享文件/提交/全量门同一时间只一个 AI；禁 `git add -A`、WIP 未清零禁 `github-sync.ps1`。

## 一、当前进行到哪一步

- **主线 40 轮（用户 2026-12-19：“继续。每轮结束后自动下一轮。直接开40轮”）**：当前 **R24/40 完成**；自动下一轮 = **R25/40**（转 GL-11c `Box`/`HashMap`/系统服务 std/async 最小可验证切片；或 GAP-07/GAP-25；或 GL-11a 剩余）。
  - **R24：GL-11b NLL 收尾——驱动风格借用回归 + 引用绑定重赋值修复**（`crates/l-hir/src/check.rs` 新 `assign_target_mutability`；新 `crates/lanc/tests/nll_driver.rs` 3 项；无新诊断码/关键字/EBNF/样本；HIR/MIR 生成/codegen 未改）：
    - R24 前：`let mut r: &i64 = &x; r = &y` 报 `E-ASSIGN-IMMUTABLE`「不能通过 `&T` 写」（`let mut m: &mut i64 = &mut x; m = &mut y` 却可以）——`place_mutability` 对裸局部先按局部类型 `Ref{mutable:false}` 判，把「写绑定 r 本身」误当「通过 `&T` 写」。
    - R24 修复：`assign_target_mutability` 只给 `Assign`/`AssignOp` 左边用——**裸局部**（`HirExprKind::Local`）按 `self.muts` 判：`let mut r` 可重绑（`&T`/`&mut T` 同），否则 `E-ASSIGN-IMMUTABLE`「这个变量没有用 `let mut` 声明」；**投影/解引用**（`*r=…`、`r.a=…`、`r[0]=…`、`s[0]=…`、`p.x=…`）仍走 `place_mutability`（`&mut T` 可写、`&T` 不可写；「不能通过 `&T` 写」/「不能通过 `*const T` / `&T` 写」保留）；其他调用点（`vec_push(v,…)` 等内建可变地点、`&mut self` 接收者、`&mut` 参数）不动。
    - **两阶段借用评估**：`p.bump(p.b)`/`c.add(c.n)`/`vec_push(v, vec_len(v))` 实测已可用（MIR 求值顺序：实参/值先算）→ **不做** Rust 式 reservation/activation 通用两阶段；剩余边界是返回借用传播/Index·Deref 精确路径。
    - **驱动风格回归**（`tests/nll_driver.rs` 3 项）：`driver_style_borrow_patterns_run`（正向 8 组：字段拆分 `&mut p.a` + 写 `p.b`；两字段共享借用并存；方法 + 自身字段实参 `p.bump(p.b)`；方法循环 + NLL；`&mut [i64]` 缓冲区 `fill(sl,4)` → 共享切片 `sum`/`first_pos` → 切片最后使用后写 `data[0]`；引用绑定重赋值运行期核对；`Vec` 循环临时切片最后读后 push；早返回 `first_pos(&data[0..4])`；`--check`+`--run` 0）；`driver_style_borrow_violations_are_rejected`（8 负例 `E-BORROW-CONFLICT`+needle：字段写后仍用、`&mut` 字段活跃时读同字段、字段借用活跃时调 `&mut self`/`&self` 方法、切片活跃时写底层、两个 `&mut p.a`、`&mut p.a` 后取 `&p.a`、`&mut p` 活跃时写 `p.b`）；`reference_binding_reassignment_requires_let_mut`（5 负例 `E-ASSIGN-IMMUTABLE`+needle：非 `let mut` 的 `&T`/`&mut T` 重绑；`*r=…`、`r.a=…`、`s[0]=…` 仍按引用可变性拒）。
    - **仍缺（GAP-29 🟡）**：函数返回借用不传播（`str_trim(m)` 的 `&str`、`&mut` 视图经函数返回）；Index/Deref 精确路径（`a[0]`/`a[1]` 同路径）；通用两阶段借用不做；显式生命周期参数/结构体带借用字段；真实内核/硬件跑测（GL-11d）。
  - **测试**：`nll_driver` **3/3**（3.41s）；`nll` 2/2、`borrow_soundness` 42/42、`checks` 364 保持；tests 1431→**1434**（+修复 AI 289 dap 1 = **1435** 门总数）；precheck 300.6s：`l-frontend` 66、`l-hir`+`l-borrow` 143、`clippy` 0、`checks` 364 + `nll` 2 + `nll_driver` 3 + `borrow_soundness` 42 + 18 系 57 全过（除 dap 外 677/1 ignored）；`dap` 52 passed + 1 failed（修复 AI 289 新测试 `dap_pause_while_running_stops_with_pause_reason`，与 289 提交/运行并发）→ 单独 `dap` **53/53**（19.20s）→ 判定并发/时序抖动；官方门 **exit 0 / 1435 passed / 0 failed / 6 ignored / 113 行 / 779.8s / `QUALITY GATE PASSED` / 门后孤儿 0**（`8162577`+R24；门中 `8b39c5d` 289 回填、`a3ed0f0` 290 发布脚本（无 Cargo）；代码/测试树一致；1435 = 1434 + 289 dap 1；`dap` 53/53 门内通过）；提交 `8274bd9`（+状态提交）；R24 CI 推送后触发（pending）。
  - **GL-11b / GAP-29 现状（R24 后）**：🟡 主体可用（NLL 第一刀 + 驱动风格回归/引用绑定重赋值）；**仍缺**返回借用传播、Index·Deref 精确路径、真实内核/硬件跑测、GL-11d 独立验证（证据 `docs/l9.5/gl-11b-nll-2026-12-19.md`、`gl-11b-nll-driver-2026-12-19.md`、21 §273/§274、P-39/P-40）。
  - **GL-11a/GAP-28 现状（R22 后未变）**：const 读取/运算/浮点/`as`/静态聚合/枚举/数组长度/断言/布局内建/寄存器布局/内建泛型长度；`const fn` 最小+循环/赋值+有界递归+数组下标读/数组 for-each+结构体字段读+`match` 表达式；**仍缺**位域（OQ-U-05）、const 泛型（OQ-U-06，依赖 GL-04b）、`const fn` 长度位置、字符串/非零指针静态初值、枚举 `==`、`const fn` `unsafe` → **GAP-28 仍 🟡**。
  - **P0 GAP-03 现状（R18 后未变）**：R14 字段级/部分 move；R15 for-each 含所有权元素；R16 `Shared<T>` 纯数据枚举；R17 纯数据元素复制；R18 `vec_retain` 纯数据放行 + **OQ-U-07/08/09**（`Shared<&T>`/生命周期；线程锁/SMP/HB（前置 GL-04b）；`Vec` owned move/消费式 for-each/条件分支流敏感（drop flags+路径敏感））；关闭口径审计→仍 🟡。
  - 证据：`docs/l9.5/gl-11b-nll-driver-2026-12-19.md`、21 §274、10 章（BR-3/§3.4/状态）、17/22 GAP-29、三环 GL-11b、手册借用段；`KNOWN_PITFALLS` P-40；台账 R24（R25 = GL-11c 等）。
  - 门/孤儿：**官方门 exit 0 / 1435 passed / 0 failed / 6 ignored / 113 行 / 779.8s / `QUALITY GATE PASSED` / 门后孤儿 0**；提交：**`8274bd9`**（5 文件 +381/−3；+状态提交）；CI 推送后触发（pending；R25 回填）。**Gate-L 未过、无发布**；P0 = GAP-03/07/25。
- **修复支线（均已提交，main）**：273–290 已提交（288 `aa2d02b` DAP 词法块隐藏/调试 stdio、288b `fa411ed` fmt、288 收尾 `0ef6a02`；289 `8162577` DAP 运行中 pause（dap 52→53）、289 回填 `8b39c5d`；290 `a3ed0f0` Linux full rpm）；291 WIP 观察中，不碰。Lead 另有 ED-54..ED-59 等文档提交。
- **待修清单**：277 条已由 281 核对删除；287/288 回填；R24 无新增待修项；新路径 `规划清单/Man语言-待修清单.md`。
- **当前工作树**：主线 R24 已提交（`8274bd9` + 状态提交）；修复 AI 290/291 WIP 与 Lead 文档 WIP 观察中，不碰。
- **边界**：**Gate-L 未过、无发布**；剩余 P0 = GAP-03/07/25；GAP-29 🟡、GAP-28 🟡 部分；诊断码 **100**。

## 二、下一步

- **主线 AI（自动下一轮）**：**R25/40**——**转 GL-11c**（D88 当前 1.0：`Box`/`HashMap`/完整 std 系统子集/async/事件循环；先评估最小可验证切片：`Box<T>` 堆所有权/`HashMap<K,V>` 或 async 语法/运行时第一步，需看现有 std 与 MIR/Drop/codegen 支持）；或 **GAP-07**（Cap 撤销/派生/UserPtr → OQ 设计 + 最小可验证）、**GAP-25**（conformance/错编译/CI 证据）；或 GL-11a 剩余（字符串静态初值/长度位置/OQ-U-05/06）；之后 P0 GAP-07 → GAP-25 → GL-11c → GL-11d/GL-11f–k → GL-08/09/10/手册/契约；按台账推进。
- **修复 AI**：续期窗口 30 轮继续待修清单；只修支线，不碰主线 core；288 已收尾（`0ef6a02`）。
- **Lead/用户**：合并/统一门以 GitHub 为准；对外只写“开发中 / Gate-L 未过 / 未发布”。
- **注意**：同一时间只一个全量门；发现修复 AI/Lead WIP 编译/测试不过时不要跑全量门；跑前看进程；改 `.ps1` 后保留 BOM（P-15）；precheck 清单要含 `checks`/`nll`/`nll_driver`/`borrow_soundness`/`dap`（R23 曾漏 `borrow_soundness` 被门抓到）。

## 三、本轮（主线 R24）新增/改动文件

- 代码：`crates/l-hir/src/check.rs`（`assign_target_mutability` + `Assign`/`AssignOp` 调用点切换；`place_mutability` 保留给投影/解引用与其他调用点）。
- 测试：新 `crates/lanc/tests/nll_driver.rs`（3 项）。
- 文档：`docs/l9.5/gl-11b-nll-driver-2026-12-19.md`（新）、10 章（BR-3/§3.4/状态）、17/22 GAP-29、三环 GL-11b、手册借用段、21 §274、`KNOWN_PITFALLS` P-40；台账、`HANDOFF.md`、`status/manifest.json`、交接。
