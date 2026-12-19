# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> **位置（2026-12-19）**：本清单在 `Man语言开发\规划清单\Man交接清单.md`；旧 Desktop 根路径与 `workspace/planning` 镜像已失效。设计文档在 `Man语言开发\设计文档\`；`workspace/` 只留恢复清单/脚本/README；恢复时随项目仓 clone。
> **战略（ED-54..ED-59，2026-12-19）**：全栈自持+开源开放 → 全栈产品线全部开发完、初具雏形且稳定后 → BOMB-01 全栈炸弹 → 野蛮生长；**Man System（系统版）+ Man-App（应用版，Pure 系统应用）双版本**；保留 MIT/不锁定、Gate-L→Gate-E→Gate-S 开工前置（Gate 压缩执行）、安全红线、ED-53 顺序；见 `规划清单\全栈炸弹首发与野蛮生长.md`、`BOMB-01全栈首发清单.md`、`Man-App应用版路线.md`。**Gate-L 仍未过、无发布**。
> 当前更新：**2026-12-19 主线 40 轮 · R20/40（GL-11a `const fn` 局部/`const` 数组下标读 + 数组 `for-each`）完成**：提交 **`09bc7b6`**；官方门 **1426 / 732.8s / 门后孤儿 0**；R1–R19、273–285 CI 均 success（R19 `758aaee` ci `50462478485`；286 域 release 仍 failure 属修复 AI 域；R20 CI pending）；**诊断码 100** 不变；测试 **1426**；下一轮 R21（GL-11a 剩余：`static`/`const` 字符串初值 或 `const fn` 字段读 或长度位置架构评估/OQ 设计稿；或转 GAP-07/GAP-25）自动开始。40 轮台账：`docs/l9.5/mainline-40-rounds-2026-12-19.md`。
> 文件名：`C:\Users\20823\Desktop\Man语言开发\规划清单\Man交接清单.md`（已入项目仓；无 workspace 镜像；已列入 `workspace/restore/workspace-manifest.json` 检查）。
> **双 AI 协作（用户 2026-12-19；`规划清单\Man语言-待修清单.md` 顶部「双 AI 简化规则」+ `AGENTS.md`）**：同仓库/同路径、**不拆 worktree、不新建交接文件**；**主线 AI 把“需要修”的功能直接写进 `规划清单\Man语言-待修清单.md` 原位置**（写前抢 `C:\Users\20823\Desktop\Man本地文件\ai-write.lock` 目录锁 → 重读 → 改 → 原子写 → 释放）；修复 AI 直接读、认领、修复、删除；**主线自己继续的留 evidence**；共享文件/提交/全量门同一时间只一个 AI；禁 `git add -A`、WIP 未清零禁 `github-sync.ps1`。

## 一、当前进行到哪一步

- **主线 40 轮（用户 2026-12-19：“继续。每轮结束后自动下一轮。直接开40轮”）**：当前 **R20/40 完成**；自动下一轮 = **R21/40**（GL-11a 剩余：`static`/`const` 字符串初值 或 `const fn` 字段读 或长度位置架构评估/OQ 设计稿；或转 GAP-07/GAP-25）。
  - **R20：GL-11a `const fn` 局部/`const` 数组下标读 + 数组 `for-each`**（`crates/l-mir/src/lower.rs` 常量求值器：`eval_const_expr` 加 `Index` 臂 + 新 `eval_const_index`；`eval_const_block` 的 `ForEach` 臂改数组迭代；新 `const_zero_value`；只改求值器，checker/HIR/MIR 生成/codegen 未改；无新诊断码/关键字/EBNF/样本）：
    - R20 前：`const fn` 里 `let a=[1,2,3]; a[i]` 落「必须是常量」；`for x in a` 显式「暂不支持 for-each」。
    - 下标读：基类型必须**数组**（局部/`const`/字面量/嵌套数组；切片/Vec 无值表示 → 显式拒绝）；整数常量下标；负值/越界 → `E-UNSUPPORTED`「const fn 的下标越界（下标 X，长度 N）」（常量字面量越界仍由 checker 报 `E-INDEX-OOB`）；`const X: i64 = A[1]`、`assert(A[2]==30)` 可用。
    - 数组 for-each：局部/`const`/字面量/全零/嵌套数组；每轮绑循环变量 + 扣 `loop_fuel`（4096）；`break`/`continue`/`return` 同整数 for；切片/Vec → 显式「只支持数组」。
    - `[0; N]` 全零数组：索引/for-each 取元素按元素类型还原零值（`const_zero_value`：Int→`Int(0)`/Bool→`Bool(false)`/Char→`Char('\0')`/Float→`Float(0.0)`；聚合/指针/枚举/结构体仍 `Zero`），修 `z[3]+z[4]` 报「操作数不是整数常量」。
    - **仍拒**：非 `const fn` 调用、切片/Vec for-each、字段/下标/解引用赋值、结构体/元组字段读（`s.f`）、`unsafe`/`unchecked`、`const fn` 结果进数组长度（resolve 未接）。
  - **测试**：`const_fn.rs` 新 `const_fn_local_arrays_index_and_foreach_run`（`ARRAY_SRC`：`const A`/`X=A[1]`/`assert(A[2]==30)`/`sum_arr`/`sum_local`（`for i in 0..4 { s += a[i] }`）/`nested` 双层 for-each/`pick(i)`/`early_break`/`zero_arr`；`--check`+`--run` 0）；新增负例 `index_oob.man`（`a[n]`，n=2 →「const fn 的下标越界」）；**移除**旧 `foreach.man` 负例；`assign_index.man` 等保持；`const_fn` **6/6**（5.25s）；测试总数 1425→**1426**；precheck 628/1 ignored（260.8s；clippy 0）；全仓 **1426**（确认：1425 + `const_fn` 新测试 1）。
  - **GL-11a / GAP-28 现状（R20 后）**：const 读取/运算/浮点/`as`/静态聚合/枚举/数组长度/断言/布局内建/寄存器布局/内建泛型长度；`const fn` 最小+循环/赋值+R19 有界递归+**R20 数组下标读/数组 for-each** ✅；**仍缺**：位域（**OQ-U-05**）、const 泛型（**OQ-U-06**，依赖 GL-04b）、`const fn` **长度位置**、字符串/非零指针静态初值、长度位置比较/逻辑/浮点、`const fn` 字段读 → **GAP-28 仍 🟡 未关闭**。
  - **P0 GAP-03 现状（R18 后未变）**：R14 字段级/部分 move；R15 for-each 含所有权元素；R16 `Shared<T>` 纯数据枚举；R17 纯数据元素复制；R18 `vec_retain` 纯数据放行 + **OQ-U-07/08/09**（`Shared<&T>`/生命周期；线程锁/SMP/HB（前置 GL-04b）；`Vec` owned move/消费式 for-each/条件分支流敏感（drop flags+路径敏感））；关闭口径审计→仍 🟡；**Gate-L 未过、无发布**。
  - 证据：`docs/l9.5/gl-11a-const-fn-arrays-2026-12-19.md`、21 §270、05 const fn 行、17/22/三环 R20 注、手册 const fn 限制、R19/R12 证据 R20 注；`KNOWN_PITFALLS` P-36；台账 R20（R21 = GL-11a 剩余）。
  - 门/孤儿：**官方门 exit 0 / 1426 passed / 0 failed / 6 ignored / 111 行 / 732.8s / `QUALITY GATE PASSED` / 门后孤儿 0**（`758aaee` + R20；门中 `44d832a` 286d/`d61e831` 286e 仅 dist/windows 脚本+文档，无 Cargo；代码/测试树一致；1426 = 1425 + `const_fn` 新测试 1）；提交：**`09bc7b6`**（7 文件 +306/−13；状态提交紧随）；CI 推送后触发（pending；R21 回填）。**R1–R19 CI** 全 success；**273–285 CI** 全 success；**286 域 release 仍 failure** 待修复 AI 处理。
- **修复支线（均已提交，main）**：273–285 已提交；**286 `f480ce7`**（Inno full 化）、**286 二改 `54e6d48`**、**286c `943356c`**（ci success；**286 域 release 仍 failure** `50459401938`/`50460752386`，待修复 AI 处理）；287 WIP 观察中，不碰。Lead 另有 ED-54..ED-59 等文档提交（`8365a7e`/`1807c7b`/`78683d2`/`275ef87`/`7472432`/`12d2978` 等）。
- **待修清单**：277 条已由 281 核对删除；R20 无新增待修项；新路径 `规划清单/Man语言-待修清单.md`。
- **当前工作树**：主线 R20 已提交（`09bc7b6` + 状态提交）；修复 AI 287 WIP 与 Lead 文档 WIP 观察中，不碰。
- **边界**：**Gate-L 未过、无发布**；剩余 P0 = GAP-03/07/25；GAP-28 🟡 部分；诊断码 **100**。

## 二、下一步

- **主线 AI（自动下一轮）**：**R21/40**——**GL-11a 剩余**（R20 已落 `const fn` 局部/`const` 数组下标读 + 数组 for-each；剩余可验证项：`static`/`const` 字符串初值（`&str` 落 rodata + fat 指针）、`const fn` 结构体/元组字段读（`s.f` 从 `Aggregate` 按字段序取）、`const fn` 长度位置（架构决策：把长度求值接到 const 求值器/共享求值器，可能跨 1–2 轮）、位域 **OQ-U-05**/const 泛型 **OQ-U-06** 设计稿）；或按计划转 **GAP-07**（Cap 撤销/派生/UserPtr/MMIO 解映射 → 先设计/OQ）或 **GAP-25**；之后 P0 GAP-07 → GAP-25 → GL-11b → GL-11c → GL-11d/GL-11f–k → GL-08/09/10/手册/契约；按台账推进。
- **修复 AI**：续期窗口 30 轮继续待修清单；只修支线，不碰主线 core；286 域 release 失败待其处理。
- **Lead/用户**：合并/统一门以 GitHub 为准；对外只写“开发中 / Gate-L 未过 / 未发布”。
- **注意**：同一时间只一个全量门；发现修复 AI/Lead WIP 编译/测试不过时不要跑全量门；跑前看进程；改 `.ps1` 后保留 BOM（P-15）。

## 三、本轮（主线 R20）新增/改动文件

- 代码：`crates/l-mir/src/lower.rs`（`eval_const_expr` 加 `Index` 臂；新 `eval_const_index`；`ForEach` 数组迭代；新 `const_zero_value`）。
- 测试：`crates/lanc/tests/const_fn.rs`（新 `ARRAY_SRC` + `const_fn_local_arrays_index_and_foreach_run`；移除 `foreach.man` 负例；新 `index_oob.man`；文件头注释）。
- 文档：`docs/l9.5/gl-11a-const-fn-arrays-2026-12-19.md`（新）、R19/R12 证据 R20 注、台账；`KNOWN_PITFALLS` P-36/P-35；`设计文档/` 05/17/21 §270/22、`规划清单/` 三环/交接、手册；`HANDOFF.md`、`status/manifest.json`。
