# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> **位置（2026-12-19）**：本清单在 `Man语言开发\规划清单\Man交接清单.md`；旧 Desktop 根路径与 `workspace/planning` 镜像已失效。设计文档在 `Man语言开发\设计文档\`；`workspace/` 只留恢复清单/脚本/README；恢复时随项目仓 clone。
> **战略（ED-54..ED-59，2026-12-19）**：全栈自持+开源开放 → 全栈产品线全部开发完、初具雏形且稳定后 → BOMB-01 全栈炸弹 → 野蛮生长；**Man System（系统版）+ Man-App（应用版，Pure 系统应用）双版本**；保留 MIT/不锁定、Gate-L→Gate-E→Gate-S 开工前置（Gate 压缩执行）、安全红线、ED-53 顺序；见 `规划清单\全栈炸弹首发与野蛮生长.md`、`BOMB-01全栈首发清单.md`、`Man-App应用版路线.md`。**Gate-L 仍未过、无发布**。
> 当前更新：**2026-12-19 主线 40 轮 · R22/40（GL-11a `match` 表达式进常量求值）完成**：提交 **`1220ff9`**；官方门 **1428 / 613.9s / 门后孤儿 0**；R1–R21、273–285 CI 均 success（R21 `55393dd` ci `50465837713`/release `50465837716`；286f `1ca78ba` release 转绿；287 `49049ce` Linux full deb in_progress；R22 CI pending）；**诊断码 100** 不变；测试 **1428**；下一轮 R23（GL-11a 剩余：`static`/`const` 字符串初值 或 长度位置架构评估/OQ 设计稿；或转 GAP-07/GAP-25）自动开始。40 轮台账：`docs/l9.5/mainline-40-rounds-2026-12-19.md`。
> 文件名：`C:\Users\20823\Desktop\Man语言开发\规划清单\Man交接清单.md`（已入项目仓；无 workspace 镜像；已列入 `workspace/restore/workspace-manifest.json` 检查）。
> **双 AI 协作（用户 2026-12-19；`规划清单\Man语言-待修清单.md` 顶部「双 AI 简化规则」+ `AGENTS.md`）**：同仓库/同路径、**不拆 worktree、不新建交接文件**；**主线 AI 把“需要修”的功能直接写进 `规划清单\Man语言-待修清单.md` 原位置**（写前抢 `C:\Users\20823\Desktop\Man本地文件\ai-write.lock` 目录锁 → 重读 → 改 → 原子写 → 释放）；修复 AI 直接读、认领、修复、删除；**主线自己继续的留 evidence**；共享文件/提交/全量门同一时间只一个 AI；禁 `git add -A`、WIP 未清零禁 `github-sync.ps1`。

## 一、当前进行到哪一步

- **主线 40 轮（用户 2026-12-19：“继续。每轮结束后自动下一轮。直接开40轮”）**：当前 **R22/40 完成**；自动下一轮 = **R23/40**（GL-11a 剩余：`static`/`const` 字符串初值 或 长度位置架构评估/OQ 设计稿；或转 GAP-07/GAP-25）。
  - **R22：GL-11a `match` 表达式进常量求值**（`crates/l-mir/src/lower.rs` 常量求值器：`eval_const_expr` 加 `Match` 臂 + 新 `eval_const_match`；import 加 `HirArm`；只改求值器，checker/HIR/MIR 生成/codegen 未改；无新诊断码/关键字/EBNF/样本）：
    - R22 前：`match` 在 `const`/`static` 初值与 `const fn` 里仍落 `_ => "必须是常量"`；HIR 已有 `HirExprKind::Match { scrutinee, arms }` + `HirArmPat::{Wild, Lit, Variant, PreludeVariant}`，checker 已保证穷尽性（`E-MATCH-NON-EXHAUSTIVE`）与绑定类型。
    - 语义：按 arm 顺序取第一个匹配——`_` 通配；字面量（`Bool` 取 `value&1`、`Char` 按 `value as u32`、`Int` 按位宽掩码比较）；枚举变体（`Aggregate[0]` 是 tag，其后载荷；`Zero` 枚举 = tag 0 + 各载荷字段 `const_zero_value`；`Option`/`Result` 走 `PreludeVariant`）；载荷绑定**追加到当前帧**（不新建帧 → arm 仍可读外层 `let`/参数；求值后截断恢复；顶层 const 无帧时临时建帧）；`Pair(_, b)` 通配载荷跳过；arm 体按 `arm.body.ty` 求值，可返回枚举/调用 const fn/算术/字段/索引；无匹配 arm 显式报错（checker 应已保证穷尽）。
    - 支持：`const X = match C`（Color）、`Y = match M`（Msg 载荷绑定）、整数/bool/char 字面量 + `_`、`Option::Some(v)`/`None`、`Result::Ok/Err`、`const fn cls/msg_n/with_base/zero_enum/second/next`、`IDLES = [Msg::Idle; 3]` 零枚举、`next(Color)` 返回枚举 + `NCN = match NC`；`const`/`assert` 可用。
    - **仍拒**：枚举 `==`/`!=`（checker `E-TYPE-MISMATCH`，用 `match` 或逐字段）；arm 里块语句/`return`（arm 体是表达式；多语句用 helper `const fn`）；非 `const fn` 调用、切片/Vec for-each、字段/下标赋值、引用基字段读、`unsafe`、`const fn` 结果进数组长度；`[v; N]` 仍只在 const/static 初值（`const fn` 局部 `[Msg::Idle; 3]` 报「`[v; N]` 的 v1 只支持常量初值」）。
  - **测试**：`const_fn.rs` 新 `const_fn_match_expressions_run`（`MATCH_SRC`：Color/Msg/Option/Result/int/bool/char/`_`；`cls`/`msg_n`/`with_base`/`zero_enum`（`IDLES`）/`second`（`Pair(_, b)`）/`next` 返回枚举 + `NCN`；13 条 assert；`--check`+`--run` 0）；`const_fn` **8/8**（3.13s）；测试总数 1427→**1428**；precheck 630/1 ignored（244.8s；clippy 0）；全仓 **1428**（确认：1427 + `const_fn` 新测试 1）。
  - **GL-11a / GAP-28 现状（R22 后）**：const 读取/运算/浮点/`as`/静态聚合/枚举/数组长度/断言/布局内建/寄存器布局/内建泛型长度；`const fn` 最小+循环/赋值+R19 有界递归+R20 数组下标读/数组 for-each+R21 结构体字段读+**R22 `match` 表达式** ✅；**仍缺**：位域（**OQ-U-05**）、const 泛型（**OQ-U-06**，依赖 GL-04b）、`const fn` **长度位置**、字符串/非零指针静态初值、长度位置比较/逻辑/浮点、枚举 `==`、`const fn` `unsafe` → **GAP-28 仍 🟡 未关闭**。
  - **P0 GAP-03 现状（R18 后未变）**：R14 字段级/部分 move；R15 for-each 含所有权元素；R16 `Shared<T>` 纯数据枚举；R17 纯数据元素复制；R18 `vec_retain` 纯数据放行 + **OQ-U-07/08/09**（`Shared<&T>`/生命周期；线程锁/SMP/HB（前置 GL-04b）；`Vec` owned move/消费式 for-each/条件分支流敏感（drop flags+路径敏感））；关闭口径审计→仍 🟡；**Gate-L 未过、无发布**。
  - 证据：`docs/l9.5/gl-11a-const-fn-match-2026-12-19.md`、21 §272、05 const fn 行、17/22/三环 R22 注、手册 const fn 限制、R21 证据 R22 注；`KNOWN_PITFALLS` P-38；台账 R22（R23 = GL-11a 剩余）。
  - 门/孤儿：**官方门 exit 0 / 1428 passed / 0 failed / 6 ignored / 111 行 / 613.9s / `QUALITY GATE PASSED` / 门后孤儿 0**（`4e4a1ba` + R22；门中 `3d64d32` 286 补充文档、`49049ce` 287 `make-deb.py`+`release.yml`（无 Cargo）；代码/测试树一致；1428 = 1427 + `const_fn` 新测试 1）；提交：**`1220ff9`**（6 文件 +306/−6；状态提交紧随）；CI 推送后触发（pending；R23 回填）。**R1–R21 CI** 全 success；**273–285 CI** 全 success；286f release 转绿；287 `49049ce` in_progress。
- **修复支线（均已提交，main）**：273–285 已提交；**286 `f480ce7`**、二改 `54e6d48`、286c `943356c`、286d `44d832a`、286e `d61e831`、**286f `1ca78ba`（release `50465216369` success → 286 域 release 转绿）**；287 WIP 观察中，不碰。Lead 另有 ED-54..ED-59 等文档提交。
- **待修清单**：277 条已由 281 核对删除；R22 无新增待修项；新路径 `规划清单/Man语言-待修清单.md`。
- **当前工作树**：主线 R22 已提交（`1220ff9` + 状态提交）；修复 AI 288 WIP 与 Lead 文档 WIP 观察中，不碰；`dist/linux/__pycache__/` 为修复 AI 287 脚本产物（未跟踪、不提交）。
- **边界**：**Gate-L 未过、无发布**；剩余 P0 = GAP-03/07/25；GAP-28 🟡 部分；诊断码 **100**。

## 二、下一步

- **主线 AI（自动下一轮）**：**R23/40**——**GL-11a 剩余**（R22 已落 `const`/`const fn` 的 `match` 表达式；剩余可验证项：`static`/`const` 字符串初值（`&str` 落 rodata + fat 指针；需 codegen 全局静态重定位，可能跨 1–2 轮）、`const fn` 长度位置（架构决策：把长度求值接到 const 求值器/共享求值器）、枚举 `==`、位域 **OQ-U-05**/const 泛型 **OQ-U-06** 设计稿）；或按计划转 **GAP-07**（Cap 撤销/派生/UserPtr/MMIO 解映射 → 先设计/OQ）或 **GAP-25**；之后 P0 GAP-07 → GAP-25 → GL-11b → GL-11c → GL-11d/GL-11f–k → GL-08/09/10/手册/契约；按台账推进。
- **修复 AI**：续期窗口 30 轮继续待修清单；只修支线，不碰主线 core；286 域 release 已转绿（286f）。
- **Lead/用户**：合并/统一门以 GitHub 为准；对外只写“开发中 / Gate-L 未过 / 未发布”。
- **注意**：同一时间只一个全量门；发现修复 AI/Lead WIP 编译/测试不过时不要跑全量门；跑前看进程；改 `.ps1` 后保留 BOM（P-15）。

## 三、本轮（主线 R22）新增/改动文件

- 代码：`crates/l-mir/src/lower.rs`（`eval_const_expr` 加 `Match` 臂；新 `eval_const_match`；import 加 `HirArm`）。
- 测试：`crates/lanc/tests/const_fn.rs`（新 `MATCH_SRC` + `const_fn_match_expressions_run`；文件头注释）。
- 文档：`docs/l9.5/gl-11a-const-fn-match-2026-12-19.md`（新）、R21 证据 R22 注、台账；`KNOWN_PITFALLS` P-38/P-37；`设计文档/` 05/17/21 §272/22、`规划清单/` 三环/交接、手册；`HANDOFF.md`、`status/manifest.json`。
