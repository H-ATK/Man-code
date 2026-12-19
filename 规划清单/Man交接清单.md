# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> **位置（2026-12-19）**：本清单在 `Man语言开发\规划清单\Man交接清单.md`；旧 Desktop 根路径与 `workspace/planning` 镜像已失效。设计文档在 `Man语言开发\设计文档\`；`workspace/` 只留恢复清单/脚本/README；恢复时随项目仓 clone。
> **战略（ED-54..ED-59，2026-12-19）**：全栈自持+开源开放 → 全栈产品线全部开发完、初具雏形且稳定后 → BOMB-01 全栈炸弹 → 野蛮生长；**Man System（系统版）+ Man-App（应用版，Pure 系统应用）双版本**；保留 MIT/不锁定、Gate-L→Gate-E→Gate-S 开工前置（Gate 压缩执行）、安全红线、ED-53 顺序；见 `规划清单\全栈炸弹首发与野蛮生长.md`、`BOMB-01全栈首发清单.md`、`Man-App应用版路线.md`。**Gate-L 仍未过、无发布**。
> 当前更新：**2026-12-19 主线 40 轮 · R23/40（GL-11b NLL 第一刀——借用按持有者最后一次使用结束）完成**：提交 **`d5257a1`**（+状态提交）；官方门 **1431 / 574.0s / 门后孤儿 0**；R1–R22、273–288 系列 CI 基本 success（R22 `3a23e9d` ci success/release failure（发布域）；286f 转绿；287 ci success；288 aa2d02b ci failure→fa411ed ci/release success；R23 CI pending）；**诊断码 100** 不变；测试 **1431**（1430 + 修复 AI 288 dap 1）；下一轮 R24（GL-11b 收尾/驱动风格借用回归/两阶段借用评估；或 GL-11c/GL-11a 剩余/GAP-07/GAP-25）自动开始。40 轮台账：`docs/l9.5/mainline-40-rounds-2026-12-19.md`。
> 文件名：`C:\Users\20823\Desktop\Man语言开发\规划清单\Man交接清单.md`（已入项目仓；无 workspace 镜像；已列入 `workspace/restore/workspace-manifest.json` 检查）。
> **双 AI 协作（用户 2026-12-19；`规划清单\Man语言-待修清单.md` 顶部「双 AI 简化规则」+ `AGENTS.md`）**：同仓库/同路径、**不拆 worktree、不新建交接文件**；**主线 AI 把“需要修”的功能直接写进 `规划清单\Man语言-待修清单.md` 原位置**（写前抢 `C:\Users\20823\Desktop\Man本地文件\ai-write.lock` 目录锁 → 重读 → 改 → 原子写 → 释放）；修复 AI 直接读、认领、修复、删除；**主线自己继续的留 evidence**；共享文件/提交/全量门同一时间只一个 AI；禁 `git add -A`、WIP 未清零禁 `github-sync.ps1`。

## 一、当前进行到哪一步

- **主线 40 轮（用户 2026-12-19：“继续。每轮结束后自动下一轮。直接开40轮”）**：当前 **R23/40 完成**；自动下一轮 = **R24/40**（GL-11b 收尾/驱动风格借用回归/两阶段借用评估；或 GL-11c/GL-11a 剩余/GAP-07/GAP-25）。
  - **R23：GL-11b NLL 第一刀——借用按持有者最后一次使用结束**（`crates/l-borrow/src/check.rs` 后向 may-活跃性；`crates/l-mir/src/verify.rs` `used_locals`/`used_locals_operand` 改 `pub` 复用；checker/HIR/MIR 生成/codegen 未改；无新诊断码/关键字/EBNF/样本）：
    - R23 前：借用是**词法**的（事实活到被借用者/持有者 `StorageDead`／作用域末）；`let r=&x; let y=*r; x=5`、`let rm=&mut x; *rm=2; x=3`、`let s=v[0..1]; let e=s[0]; vec_push(v,e+1)`、`let t=(&s) as &str; let b=str_contains(t,"e"); string_push_str(s,"!")`、循环内局部借用后写、`&mut str` 视图最后使用后改 String 全被保守拒绝（12 个既有借用冲突用例因此以“最后使用后立刻写”为样例）。
    - 语义：`compute_nll` 后向 may-活跃性（`live_in[b]=use[b]∪(live_out[b]−def[b])`、`live_out[b]=∪live_in[succ]`、语句级 `live_after[b][s]`）；use 保守多算（全部 Rvalue 变体 + Drop/asm/终结符/投影基与下标；`&x` 取地址）；def 只认简单局部赋值/`StorageLive`/`StorageDead`；具名持有者在语句后 `live_after`/块入口 `live_in`/终结符后 `live_out` 不含且**已定义**时释放；`tmp` 仍按语句作用域；**may-defined**（`defined_in` 后继并集）保证传递链下游持有者定义前不释放；重赋值仅当本语句为持有者**新建事实**（`r=&x`/`r=&mut x`/转引用目标即 r）才释放旧事实（`t=cast(copy _4)` pass-through 保留 pending 事实）。
    - 冲突规则不变：写活跃借用、`&mut` 活跃时读/移走、交叠借用、切片/Vec 切片/`&str` 视图活跃时改底层、循环同轮仍用、`x=*r`（写语句还要读）、字段借用 `&p.x` 活跃时 `p.x=…`、`unsafe` 不解除——全部照旧 `E-BORROW-CONFLICT`；诊断 help 改 NLL 口径（仍含 `NLL` 关键词，`the_diagnostic_explains_no_nll` 通过）。
    - **仍拒/仍缺**：`&T`/`&mut T` 绑定重赋值仍 `E-ASSIGN-IMMUTABLE`（v1 既有：不能通过 `&T` 写）；函数返回借用不传播（`str_trim(m)` 的 `&str` 不登记）；两阶段借用、返回借用/视图传播、显式生命周期参数、Index/Deref 精确路径、真实驱动/内核借用回归、GL-11d 独立验证；may-活跃性保守（Index 下标/asm 输出多算 use，只少释放不漏报）。
  - **测试**：新 `crates/lanc/tests/nll.rs` **2 项**（`nll_releases_borrows_at_last_use_and_runs`：正向 10 例（共享/可变/顺序借用、Vec 切片、循环内局部切片、数组切片、`&str`、`&mut str` 视图、`match *rc`、`if` 块）`--check`+`--run` 0；`active_borrows_still_reject_writes`：负向 9 例 `E-BORROW-CONFLICT`+needle）；`checks.rs` 12 处借用冲突用例改为在写**之后再用一次**借用（`vec_slice_borrow`/`ref_slice_push`/`arr_slice_write`/`arr_slice_reassign`/`mut_slice_slice_write`/`mutref_slice_write`/`vec_ref_borrow`/`vec_mutref_borrow`/`refref_index_push`/`try_reserve_borrow`/`str_pred_view_then_push`/`str_trim_mut_then_push`/`str_rfind_mut_then_push`/`str_slice_borrow`/`unsafe_borrow`；`str_trim_view_then_push` 写后用 `v`（返回的 `t` 不传播））；`nll` **2/2**（2.95s；正向 13 例）；`borrow_soundness` 3 例按 NLL 更新（写/读后仍用）+ `nll` 正向 11/12/13 → **42/42**；tests 1428→**1430**（+修复 AI 288 dap 1 = **1431** 门总数）；门首跑：fmt 失败（修复 AI 288 `aa2d02b` 的 `dap.rs` 漏 fmt → 修复 AI 288b `fa411ed` 自修；主线无需动）+ `borrow_soundness` 3 例 → 更新后 precheck 复跑 **726/1 ignored（47 行；checks 364+nll 2+borrow_soundness 42+dap 52+18 系 517/1 ignored；clippy 0；206.1s）**；官方门复跑 **exit 0 / 1431 passed / 0 failed / 6 ignored / 112 行 / 574.0s / `QUALITY GATE PASSED` / 门后孤儿 0**（`fa411ed`+R23；门中 `0ef6a02` 仅 288 收尾文档，无 Cargo；代码/测试树一致；1431 = 1430 + 288 dap 1）；提交 `d5257a1`（+状态提交）；R23 CI 推送后触发（pending）。
  - **GAP-29 / GL-11b 现状（R23 后）**：🟡 第一刀落地（NLL 按持有者最后使用结束；正向 10 例运行通过；冲突回归保持）；**仍缺**真实驱动/内核借用模式回归、两阶段借用、返回借用/`&mut` 视图传播、`&T` 绑定重赋值限制、Index/Deref 精确路径、GL-11d 独立验证（证据 `docs/l9.5/gl-11b-nll-2026-12-19.md`、21 §273、P-39）。
  - **GL-11a/GAP-28 现状（R22 后未变）**：const 读取/运算/浮点/`as`/静态聚合/枚举/数组长度/断言/布局内建/寄存器布局/内建泛型长度；`const fn` 最小+循环/赋值+有界递归+数组下标读/数组 for-each+结构体字段读+`match` 表达式；**仍缺**位域（OQ-U-05）、const 泛型（OQ-U-06，依赖 GL-04b）、`const fn` 长度位置、字符串/非零指针静态初值、枚举 `==`、`const fn` `unsafe` → **GAP-28 仍 🟡**。
  - **P0 GAP-03 现状（R18 后未变）**：R14 字段级/部分 move；R15 for-each 含所有权元素；R16 `Shared<T>` 纯数据枚举；R17 纯数据元素复制；R18 `vec_retain` 纯数据放行 + **OQ-U-07/08/09**（`Shared<&T>`/生命周期；线程锁/SMP/HB（前置 GL-04b）；`Vec` owned move/消费式 for-each/条件分支流敏感（drop flags+路径敏感））；关闭口径审计→仍 🟡。
  - 证据：`docs/l9.5/gl-11b-nll-2026-12-19.md`、21 §273、10 章（BR-3/§3.1/§3.4/诊断/状态）、02/16/17、22 GAP-29、三环 GL-11b、手册借用段；`KNOWN_PITFALLS` P-39；台账 R23（R24 = GL-11b 收尾/GL-11c 等）。
  - 门/孤儿：**官方门 exit 0 / 1431 passed / 0 failed / 6 ignored / 112 行 / 574.0s / `QUALITY GATE PASSED` / 门后孤儿 0**；提交：**`d5257a1`**（8 文件 +605/−31；+状态提交）；CI 推送后触发（pending；R24 回填）。**Gate-L 未过、无发布**；P0 = GAP-03/07/25。
- **修复支线（均已提交，main）**：273–288 已提交（含 288 `aa2d02b` DAP 词法块隐藏/调试 stdio；其 `dap.rs` 漏 fmt 由主线补）；286f `1ca78ba` release 转绿；**287/287b/287 收尾 `55493fe`**（Linux full deb 进 release 并实跑通过；`ca3ed37` 修 pipefail；287 已回填待修）；288 WIP 观察中，不碰。Lead 另有 ED-54..ED-59 等文档提交。
- **待修清单**：277 条已由 281 核对删除；287 回填；R23 无新增待修项；新路径 `规划清单/Man语言-待修清单.md`。
- **当前工作树**：主线 R23 已提交（`d5257a1` + 状态提交）；修复 AI 289 WIP 与 Lead 文档 WIP 观察中，不碰；`dist/linux/__pycache__/` 为修复 AI 287 脚本产物（未跟踪、不提交）。
- **边界**：**Gate-L 未过、无发布**；剩余 P0 = GAP-03/07/25；GAP-29 🟡、GAP-28 🟡 部分；诊断码 **100**。

## 二、下一步

- **主线 AI（自动下一轮）**：**R24/40**——**GL-11b 收尾/驱动风格借用回归**（R23 已落 NLL 第一刀；可验证项：`while`/`for`/`if`/`match` 嵌套下的借用模式、字段+切片+`&mut` 组合、两阶段借用评估（`v.push(v.len())`）、返回借用/`&mut` 视图传播、真实驱动风格借用模式集、`&T` 绑定重赋值限制评估）；或转 **GL-11c**（`Box`/`HashMap`/系统服务 std/async）或 **GL-11a 剩余**（字符串静态初值/长度位置/OQ-U-05/06）或 **GAP-07/GAP-25**；之后 P0 GAP-07 → GAP-25 → GL-11c → GL-11d/GL-11f–k → GL-08/09/10/手册/契约；按台账推进。
- **修复 AI**：续期窗口 30 轮继续待修清单；只修支线，不碰主线 core；287 已收尾（`55493fe`）。
- **Lead/用户**：合并/统一门以 GitHub 为准；对外只写“开发中 / Gate-L 未过 / 未发布”。
- **注意**：同一时间只一个全量门；发现修复 AI/Lead WIP 编译/测试不过时不要跑全量门；跑前看进程；改 `.ps1` 后保留 BOM（P-15）。

## 三、本轮（主线 R23）新增/改动文件

- 代码：`crates/l-borrow/src/check.rs`（`NllLive`/`stmt_use_def`/`term_use`/`compute_nll`/`holder_is_tmp`/`holder_live_or_pending`；`check_fn` 接入 `nll`/`defined_in`、块入口/语句后/终结符后释放、重赋值 pass-through 判定；诊断 help 改 NLL 口径）；`crates/l-mir/src/verify.rs`（`used_locals`/`used_locals_operand` 改 `pub`）。
- 测试：新 `crates/lanc/tests/nll.rs`（2 项）；`crates/lanc/tests/checks.rs`（12+ 个借用冲突用例改为写后仍用；`str_trim_view_then_push` 用 `v`）。
- 文档：`docs/l9.5/gl-11b-nll-2026-12-19.md`（新）、10 章（BR-3/§3.1/§3.4/诊断/状态）、02/16/17、22 GAP-29、三环 GL-11b、手册借用段、21 §273、`KNOWN_PITFALLS` P-39；台账、`HANDOFF.md`、`status/manifest.json`、交接。
