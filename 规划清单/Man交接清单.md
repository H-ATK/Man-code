# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> **位置（2026-12-19）**：本清单在 `Man语言开发\规划清单\Man交接清单.md`；旧 Desktop 根路径与 `workspace/planning` 镜像已失效。设计文档在 `Man语言开发\设计文档\`；`workspace/` 只留恢复清单/脚本/README；恢复时随项目仓 clone。
> **战略（ED-54..ED-59，2026-12-19）**：全栈自持+开源开放 → 全栈产品线全部开发完、初具雏形且稳定后 → BOMB-01 全栈炸弹 → 野蛮生长；**Man System（系统版）+ Man-App（应用版，Pure 系统应用）双版本**；保留 MIT/不锁定、Gate-L→Gate-E→Gate-S 开工前置（Gate 压缩执行）、安全红线、ED-53 顺序；见 `规划清单\全栈炸弹首发与野蛮生长.md`、`BOMB-01全栈首发清单.md`、`Man-App应用版路线.md`。**Gate-L 仍未过、无发布**。
> 当前更新：**2026-12-19 主线 40 轮 · R19/40（GL-11a `const fn` 有界递归）完成**：提交 **`5cecd2c`**；官方门 **1425 / 747.2s / 门后孤儿 0**；R1–R18、273–285 CI 均 success（R18 `45c5e43` ci `50460550989`；286 域 release 仍 failure 属修复 AI 域；R19 CI pending）；**诊断码 100** 不变；测试 **1425**；下一轮 R20（GL-11a 剩余：`const fn` 局部数组/索引+for-each 或字符串静态初值；或 OQ 设计稿；或转 GAP-07/GAP-25）自动开始。40 轮台账：`docs/l9.5/mainline-40-rounds-2026-12-19.md`。
> 文件名：`C:\Users\20823\Desktop\Man语言开发\规划清单\Man交接清单.md`（已入项目仓；无 workspace 镜像；已列入 `workspace/restore/workspace-manifest.json` 检查）。
> **双 AI 协作（用户 2026-12-19；`规划清单\Man语言-待修清单.md` 顶部「双 AI 简化规则」+ `AGENTS.md`）**：同仓库/同路径、**不拆 worktree、不新建交接文件**；**主线 AI 把“需要修”的功能直接写进 `规划清单\Man语言-待修清单.md` 原位置**（写前抢 `C:\Users\20823\Desktop\Man本地文件\ai-write.lock` 目录锁 → 重读 → 改 → 原子写 → 释放）；修复 AI 直接读、认领、修复、删除；**主线自己继续的留 evidence**；共享文件/提交/全量门同一时间只一个 AI；禁 `git add -A`、WIP 未清零禁 `github-sync.ps1`。

## 一、当前进行到哪一步

- **主线 40 轮（用户 2026-12-19：“继续。每轮结束后自动下一轮。直接开40轮”）**：当前 **R19/40 完成**；自动下一轮 = **R20/40**（GL-11a 剩余：`const fn` 局部数组/索引+for-each 或字符串静态初值；或 OQ 设计稿；或转 GAP-07/GAP-25）。
  - **R19：GL-11a `const fn` 有界递归**（`crates/l-mir/src/lower.rs::eval_const_call` 删除 `fn_stack.contains` 一刀切拒绝；保留深度 ≤32 层 + 调用预算 1024 次双封顶；无新诊断码/关键字/EBNF/样本；只改常量求值器，MIR/代码生成/checker 未改）：
    - R19 前：`const fn fact/fib/互递归` 一律 `E-UNSUPPORTED`「递归调用暂不支持」；但求值器已有深度 32、调用 fuel 1024、循环迭代 4096 封顶。
    - R19 语义：**递归允许但有界**——`fact(10)`（11 层/11 次）、`fib(10)`（~177 次/11 层）、`is_even`/`is_odd` 互递归可作 `const`/`static` 初值与 `assert`；调用嵌套 >32 层或死递归 → `E-UNSUPPORTED`「const fn 调用嵌套过深（上限 32 层）」；调用预算用尽 →「超出 fuel 上限（const fn 调用预算 1024 次；递归也计入该预算）」；循环迭代 4096 不变；运行期仍是普通函数（`fact(6)==720`）。
    - **仍拒**：非 `const fn` 调用、`for-each`、字段/下标/解引用赋值、`unsafe`/`unchecked`、`const fn` 结果进数组长度（resolve 未接）；运行期调用不受限。
  - **测试**：`const_fn.rs` 新 `const_fn_recursion_is_bounded_and_runs`（`RECURSION_SRC`：fact/fib/互递归 + 4 条 `assert` + 运行期 `fact(6)==720`）；`recursion.man` 负例改「嵌套过深」；新增 `recursion_depth.man`（`down(40)` 41 层 →「嵌套过深」）；`depth.man`/`fuel.man` 保持；`const_fn` **5/5**（1.96s）；测试总数 1424→**1425**；precheck 627/1 ignored（257.1s；clippy 0）；全仓 **1425**（确认：1424 + `const_fn` 新测试 1）。
  - **GL-11a / GAP-28 现状（R19 后）**：const 读取/运算/浮点/`as`/静态聚合/枚举/数组长度/断言/布局内建/寄存器布局/内建泛型长度/`const fn`（最小 + 循环/赋值 + **有界递归**）✅；**仍缺**：位域（**OQ-U-05** 待设计）、const 泛型（**OQ-U-06** 待设计/依赖 GL-04b）、`const fn` **长度位置**（resolve 未接函数调用）、`const fn` `for-each`/局部数组·索引（R19 探测 `let a=[..]`+`a[i]` 仍「必须是常量」）、字符串/非零指针静态初值、长度位置比较/逻辑/浮点求值 → **GAP-28 仍 🟡 未关闭**。
  - **P0 GAP-03 现状（R18 后未变）**：R14 字段级/部分 move ✅；R15 for-each 含所有权元素 ✅；R16 `Shared<T>` 纯数据枚举 ✅；R17 纯数据元素复制 ✅；R18 `vec_retain` 纯数据放行 + **OQ-U-07/08/09**（`Shared<&T>`/生命周期；线程锁/SMP/HB（前置 GL-04b）；`Vec` owned move/消费式 for-each/条件分支流敏感（drop flags+路径敏感））✅（登记/评审，不实现）；关闭口径审计→仍 🟡；**Gate-L 未过、无发布**。
  - 证据：`docs/l9.5/gl-11a-const-fn-recursion-2026-12-19.md`、21 §269、05 const fn 行、17/22/三环 R19 注、手册 const fn 限制、R11/R12 证据 R19 注；`KNOWN_PITFALLS` P-35；台账 R19（R20 = GL-11a 剩余）。
  - 门/孤儿：**官方门 exit 0 / 1425 passed / 0 failed / 6 ignored / 111 行 / 747.2s / `QUALITY GATE PASSED` / 门后孤儿 0**（`54e6d48` + R19；**门期间无提交**；代码/测试树完全一致；1425 = 1424 + `const_fn` 新测试 1）。
  - 提交：**`5cecd2c`**（7 文件 +131/−16；状态提交紧随）；CI 推送后触发（pending；R20 回填）。**R1–R18 CI** 全 success（R17 `9b3f3ec` ci `50458627326`/release `50458627325`；**R18 `45c5e43` ci `50460550989` success**/release `50460551029` failure）；**273–285 CI** 全 success；**286 域 release 仍 failure**（`f480ce7` release `50459401938`、二改 `54e6d48` ci `50460752344` success/release `50460752386` failure — 修复 AI 域）；**R19 CI** 推送后触发。
- **修复支线（均已提交，main）**：273–285 已提交；**286 `f480ce7`**（Inno 安装器 full 化；ci success / release `50459401938` failure）；287 WIP 观察中，不碰。Lead 另有编辑器/驱动库/规划/文档迁入 project/ED-54..ED-59 等文档提交（`94cbf05`/`9fd38e3`/`58e6e6b`/`2363170`/`8365a7e`/`1807c7b`/`78683d2`/`275ef87`/`7472432`/`12d2978` 等），不要覆盖。
- **待修清单**：277 条已由 281 核对删除；R19 无新增待修项；新路径 `规划清单/Man语言-待修清单.md`。
- **当前工作树**：主线 R19 已提交（`5cecd2c` + 状态提交）；修复 AI 287 WIP（`dist/windows/inno-*`/`manifest-helper.ps1`）与 Lead 文档 WIP 观察中，不碰。
- **边界**：**Gate-L 未过、无发布**；剩余 P0 = GAP-03/07/25；GAP-28 🟡 部分；诊断码 **100**。

## 二、下一步

- **主线 AI（自动下一轮）**：**R20/40**——**GL-11a 剩余**（R19 已落 `const fn` 有界递归；剩余可验证项：`const fn` 局部数组/索引 + `for-each`（常量求值器支持数组值迭代/索引，与长度位置解耦；R19 探测 `let a=[..]`+`a[i]` 仍「必须是常量」）、`static`/`const` 字符串初值（`&str` 落 rodata + fat 指针）、`const fn` 长度位置（需把 const 求值接进 resolve/或将长度求值后移）、位域 **OQ-U-05**/const 泛型 **OQ-U-06** 设计稿）；或按计划转 **GAP-07**（Cap 撤销/派生/UserPtr/MMIO 解映射 → 先设计/OQ）或 **GAP-25**；之后 P0 GAP-07 → GAP-25 → GL-11b → GL-11c → GL-11d/GL-11f–k → GL-08/09/10/手册/契约；按台账推进。
- **修复 AI**：续期窗口 30 轮继续待修清单；只修支线，不碰主线 core；286 release 失败待其处理。
- **Lead/用户**：合并/统一门以 GitHub 为准；对外只写“开发中 / Gate-L 未过 / 未发布”。
- **注意**：同一时间只一个全量门；发现修复 AI/Lead WIP 编译/测试不过时不要跑全量门；跑前看进程；改 `.ps1` 后保留 BOM（P-15）。

## 三、本轮（主线 R19）新增/改动文件

- 代码：`crates/l-mir/src/lower.rs`（常量求值器 `eval_const_call` 删递归拒绝/文案/注释）。
- 测试：`crates/lanc/tests/const_fn.rs`（新 `RECURSION_SRC` + `const_fn_recursion_is_bounded_and_runs`；`recursion.man` 改「嵌套过深」；新 `recursion_depth.man`；文件头注释）。
- 文档：`docs/l9.5/gl-11a-const-fn-recursion-2026-12-19.md`（新）、R11/R12 证据 R19 注、台账；`KNOWN_PITFALLS` P-35；`设计文档/` 05/17/21 §269/22、`规划清单/` 三环/交接、手册；`HANDOFF.md`、`status/manifest.json`。
