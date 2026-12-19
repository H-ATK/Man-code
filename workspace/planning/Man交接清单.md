# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> 当前更新：**2026-12-19 主线 40 轮 · R7/40（GL-11a 编译期断言 `const _: () = assert(cond)`）完成**：提交 **`89e044a`**；官方门 **1384 / 611.3s / 门后孤儿 0**（含修复 AI 273 `6b914b1`）；R1–R6 CI 均 success；**诊断码 100**（新增 `E-ASSERT-FAILED`）；下一轮 R8 自动开始。40 轮台账：`docs/l9.5/mainline-40-rounds-2026-12-19.md`。HANDOFF 只保留当前（旧稿归档 `Man本地文件\HANDOFF-archive-20261219.md`）。
> 文件名：`C:\Users\20823\Desktop\Man交接清单.md`（镜像 `workspace/planning/Man交接清单.md`；已加入 `workspace/restore/workspace-manifest.json`）。
> **双 AI 协作（用户 2026-12-19；`Man语言-待修清单.md` 顶部「双 AI 简化规则」+ `AGENTS.md`）**：同仓库/同路径、**不拆 worktree、不新建交接文件**；**主线 AI 把“需要修”的功能直接写进 `Man语言-待修清单.md` 原位置**（写前抢 `C:\Users\20823\Desktop\Man本地文件\ai-write.lock` 目录锁 → 重读 → 改 → 原子写 → 释放）；修复 AI 直接读、认领、修复、删除；**主线自己继续的留 evidence**；共享文件/提交/全量门同一时间只一个 AI；禁 `git add -A`、WIP 未清零禁 `github-sync.ps1`。

## 一、当前进行到哪一步

- **主线 40 轮（用户 2026-12-19：“继续。每轮结束后自动下一轮。直接开40轮”）**：当前 **R7/40 完成**；自动下一轮 = **R8/40**。
  - **R7：编译期断言 `const _: () = assert(cond)`**：`const _` 匿名常量（可重复、不进名字表、不可读、不生成运行期代码；resolve 跳过 `consts`/`const_asts` 登记与重复检查）；`assert(cond)` 在 `const`/`static` 初值里编译期判定（条件必须 bool；方言 = 现有常量表达式：整数/浮点/char/bool 运算与比较、`const` 引用、`as`）；真→通过；假→**`E-ASSERT-FAILED`（新诊断码 100）**；非 bool→`E-TYPE-MISMATCH`；消息参数/函数调用/除零→`E-UNSUPPORTED`；命名常量重复仍 `E-RESOLVE-DUPLICATE`；无 EBNF/关键字/BI 改动；**`size_of`/`align_of`/`offset_of` 未做**（布局断言仍靠测试）。
  - 测试：新 `crates/lanc/tests/const_assert.rs` **3 项**（14 真/4 失败/7 边界）；定向 `const_assert` **3/3**；`l-frontend` **66 passed**（含 contract 码表 ↔ docs、关键字 27）；`checks` 363+1 ignored + const 系 = **390 passed / 1 ignored**；`clippy` 0；全仓 **1384**（1379 + 修复 AI 273 `dap 41→42`/`bin 59→60` +2 + R7 3）。
  - 诊断码：**100**（`E-*` 97 + `W-*` 3）；18 章 §3.0 由 `scripts/gen-diag-list.ps1` 重生成（脚本 BOM 保留，P-15）；`docs/l2/diagnostics.md`、AGENTS、`diag_codes=100` 同步。
  - 证据：`docs/l9.5/gl-11a-const-assert-2026-12-19.md`、21 §257、台账；`KNOWN_PITFALLS` P-23。
  - 门/孤儿：**官方门 exit 0 / 1384 passed / 0 failed / 6 ignored / 102 result 行 / 611.3s / `QUALITY GATE PASSED`**（fmt/clippy/Linux musl 过；QEMU boot smoke 1 + H1 fuzz 1）；**门后孤儿 0**；并发窗口：门启动时修复 AI 273 为 WIP、运行中提交 `6b914b1`；提交前后 `dap.rs`/`tests/dap.rs` SHA-256 未变 → 门树=最终树。
  - 提交：**`89e044a`**（feature/docs；状态提交紧随其后）；CI 推送后触发（pending；R8 回填）。**R1 CI** `50427510466` success；**R2 CI** `50429056611` success；**R3 CI** `50431475477` success；**R4 CI** `50433842462` success；**R5 CI** `50436053284` success；**R6 CI** `50438014326` success。
- **修复支线（均已提交，main）**：
  - 266–272 全部提交（272 `19f95f7` 收口）；**用户续期 130→160**，续期窗口首轮 **273 `6b914b1`**（DAP `next` 越过调用；`dap 41→42`、`bin 59→60`；`1379→1381`）已提交；续期窗口 30 轮继续待修清单。
  - Lead 另有文档/工作区提交（UI 拆分、五仓库恢复清单等：`135624a`/`d70abe2` 等），不要覆盖。
- **待修清单**：主线继续项（字符串/非零指针初值、`size_of`/`align_of`/`offset_of` 布局内建、长度里的比较·逻辑·浮点求值、const fn/fuel/const 泛型/位域等）留 evidence，**不写待修清单**。镜像与桌面一致（`sync-workspace -Check` 通过）。
- **当前工作树**：主线 R7 已提交（`89e044a` + 状态提交）；修复 AI 273 已提交（`6b914b1`）；工作树干净；无 worktree、无 `feature/gate-l` 分支。
- **边界**：**Gate-L 未过、无发布**；剩余 P0 = GAP-03/07/25；GAP-28 🟡 部分；诊断码 **100**。

## 二、下一步

- **主线 AI（自动下一轮）**：**R8/40**——位域/寄存器布局（先核对 05/08/12/22 设计；`size_of`/`align_of`/`offset_of` 等布局内建很可能要先补，让 `const _: () = assert(size_of::<S>() == N)` 真正可写）；之后 R9–R10 位域/寄存器、R11 `const fn`/fuel、R12 GL-11a 收口审计……；按台账 40 轮计划推进（GL-11a 收尾 → P0 GAP-03/07/25 → GL-11b → GL-11c → GL-11d/GL-11f–k → GL-08/09/10/手册/契约）。
- **修复 AI**：额度用尽、无自动轮（除非用户续期）；待修清单剩余项由用户/Lead 决定。
- **Lead/用户**：合并/统一门以 GitHub 为准；对外只写“开发中 / Gate-L 未过 / 未发布”。
- **注意**：同一时间只一个全量门；发现修复 AI/Lead WIP 编译/测试不过时不要跑全量门；跑前看进程；改 `.ps1` 后保留 BOM（P-15）。

## 三、本轮（主线 R7）新增/改动文件

- 代码：`crates/l-frontend/src/diag.rs`（`E-ASSERT-FAILED` + `codes::ALL`）；`crates/l-hir/src/resolve.rs`（`const _` 匿名豁免）；`crates/l-mir/src/lower.rs`（`eval_const_assert` + `HirCallee::Assert` 常量分支 + `const_err_is_assert_failure`/`const_assert_message`）；`scripts/gen-diag-list.ps1`（文案；BOM 保持）。
- 测试：`crates/lanc/tests/const_assert.rs`（新，3 项）。
- 文档：`docs/l9.5/gl-11a-const-assert-2026-12-19.md`（新）、`docs/l9.5/mainline-40-rounds-2026-12-19.md`、`docs/l2/diagnostics.md`；`KNOWN_PITFALLS.md` P-23/P-15；设计文档 05/06/08/17/18/21/22、三环、手册 §2.7（+桌面 HTML）；`AGENTS.md`；`HANDOFF.md`、`status/manifest.json`、`workspace/` 镜像。
