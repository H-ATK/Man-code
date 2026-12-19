# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **位置（2026-12-19）**：本清单已迁入 `Man语言开发\规划清单\Man交接清单.md`；旧 Desktop 根路径与 `workspace/planning` 镜像已失效。双 AI 继续按本文件与 `Man语言-待修清单.md` 顶部规则执行；根迁移公告见 `AGENTS.md`。

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> 当前更新：**2026-12-19 主线 40 轮 · R15/40（P0 GAP-03 第二刀：for-each 元素所有权收口 + 迁移兼容修复）完成**：提交 **`a22694e`**；官方门 **1418 / 520.7s / 门后孤儿 0**；R1–R14、273–283 CI 均 success（R15 CI pending）；**诊断码 100** 不变；下一轮 R16（P0 GAP-03 第三刀）自动开始。40 轮台账：`docs/l9.5/mainline-40-rounds-2026-12-19.md`。HANDOFF 只保留当前（旧稿归档 `Man本地文件\HANDOFF-archive-20261219.md`）。
> 文件名：`C:\Users\20823\Desktop\Man语言开发\规划清单\Man交接清单.md`（已入项目仓；旧 Desktop 根/`workspace/planning` 镜像已失效；已列入 `workspace/restore/workspace-manifest.json` 检查项）。
> **双 AI 协作（用户 2026-12-19；`Man语言开发\规划清单\Man语言-待修清单.md` 顶部「双 AI 简化规则」+ `AGENTS.md`）**：同仓库/同路径、**不拆 worktree、不新建交接文件**；**主线 AI 把“需要修”的功能直接写进 `Man语言开发\规划清单\Man语言-待修清单.md` 原位置**（写前抢 `C:\Users\20823\Desktop\Man本地文件\ai-write.lock` 目录锁 → 重读 → 改 → 原子写 → 释放）；修复 AI 直接读、认领、修复、删除；**主线自己继续的留 evidence**；共享文件/提交/全量门同一时间只一个 AI；禁 `git add -A`、WIP 未清零禁 `github-sync.ps1`。

## 一、当前进行到哪一步

- **主线 40 轮（用户 2026-12-19：“继续。每轮结束后自动下一轮。直接开40轮”）**：当前 **R15/40 完成**；自动下一轮 = **R16/40**（P0 GAP-03 第三刀）。
  - **R15：P0 GAP-03 第二刀——for-each 元素所有权收口**（`crates/l-hir/src/check.rs`；无新诊断码/关键字/EBNF/样本；lower/move_check/codegen 未改）：
    - R15 前实测（非 Copy 元素）：`Vec<String>` 只读偶然可跑但 `let t = s`/`drop(s)` → `<for-elem>` E-USE-AFTER-MOVE（误导）；`[String;2]` 只读 → `E-USE-AFTER-MOVE: tmp`；`&[String]` 只读 → `<for-iter>`；参数数组 `g(a:[String;2])` → **`E-DOUBLE-DROP: a`** 假阳性；数组 `drop(s)` 亦旧假阳性。根因：数组/切片 for-each 的 `Assign <for-elem> = Use(index/tmp)` 被 move_check 当 owned move 标根；Vec 路径 `for-elem` 别名拷贝允许 move/drop 会双 free。
    - R15 语义：`HirStmt::ForEach` 算元素类型后判 `is_copy`：**非 Copy → `E-UNSUPPORTED`**「`for x in xs` 的元素类型 `X` 不是 Copy；v1 的 for-each 是元素复制，暂不支持非 Copy 元素」+ help（`for i in 0..len` + `vec_pop`/`vec_remove`；或遍历 Copy 元素）；**Copy 元素全保留**（Vec<i64>、数组、`&[i64]`、`&[i64;3]`、Copy 结构体数组、`Vec<&str>`、`Vec<&dyn Trait>`；只读绑定/不消费/continue/break 等 D63 语义不变）；不再落到 move_check 产生假阳性/双 drop 误报。
    - 注意：v1 **枚举恒非 Copy** → `Vec<Color>`/`Vec<Option<i64>>` for-each 被拒；`v[i]` 非 Copy 本就被拒（「下标暂只支持 Copy 元素」）；owned 元素用 `for i in 0..len` + `vec_pop`/`vec_remove`。
  - **GAP-03 仍 🟡**：R14 字段级/部分 move ✅；R15 for-each 非 Copy 收口 ✅；剩余：线程/`SpinLock`/`Mutex`/`Once`/SMP/litmus/happens-before 借用/可睡 Mutex/优先级/锁序/非 x86 ISR；`Vec` 元素级 move 全建模（现为拒绝 + vec_pop/vec_remove 显式移出）；`Shared` 聚合/引用 T（枚举/引用未支持）；条件分支部分 move 流不敏感（R14 边界）；泛型 move/Drop trait；**Gate-L 未过、无发布**；R16 起继续 P0 GAP-03。
  - 测试：新 `crates/lanc/tests/foreach_ownership.rs` **3 项**（Copy 全形态运行；9 个非 Copy 形态 E-UNSUPPORTED + 类型名 +「不是 Copy」+「for-each 是元素复制」且断言无 E-USE-AFTER-MOVE/E-DOUBLE-DROP；owned 替代路径 for i + vec_pop/vec_remove 运行）；定向 3/3；`grammar_contract` 4/4（迁移兼容修复）；precheck（308.3s）：`l-frontend` 66、`l-hir`+`l-borrow` 全过、`checks`+16 系 410/1 ignored、clippy 0（首跑 4 个 doc list lint → 改纯段落 → 0；合计 619/1 ignored，41 行）；全仓 **1418**（确认：1413 + `foreach_ownership` 3 + 282 `dap` 1 + 283 `test_cmd` 1）。
  - 证据：`docs/l9.5/gap-03-foreach-ownership-2026-12-19.md`、21 §265、台账；`KNOWN_PITFALLS` P-31；`设计文档/` 05/17/21/22、`规划清单/` 三环、手册 §5.3；R13/R14 证据保留。
  - **环境变更**：设计文档/规划清单迁入项目仓（`设计文档/`、`规划清单/`；`workspace/design|gates|planning` 镜像删除、`sync-workspace` 不再镜像、旧 Desktop 路径失效）；R15 文档改动随 Lead 迁移提交 `9fd38e3` 入库；R15 另修迁移遗留：`grammar_contract` 读旧 `workspace/design/...05` → 改读 `设计文档/05-语法完整文法.md`；`status/manifest.json` 29 处单反斜杠路径（非法 JSON 转义）→ 改 `/`（JSON 校验通过；`handoff_doc` 文案改无镜像）。
  - 门/孤儿：官方门首跑 FAILED（非 R15：门中 283 `acbc2b2` `test_cmd 19→20` 配到旧 `lanc`，唯一失败 `lanc_test_help_flag_prints_usage`；283 后 `lanc test --help` exit 0）；重跑又暴露迁移遗留（`grammar_contract` 读旧镜像；`manifest.json` 非法转义）→ 均已修；**最终门 exit 0 / 1418 passed / 0 failed / 6 ignored / 109 行 / 520.7s / `QUALITY GATE PASSED` / 门后孤儿 0**（`9fd38e3` + R15 + 修复；Lead 文档 `fcf432d`/`4e66088`；代码/测试树一致；1418 = 1413 + foreach 3 + 282 dap 1 + 283 test_cmd 1）。
  - 提交：**`a22694e`**（6 文件 +374/−13；状态提交紧随）；CI 推送后触发（pending；R16 回填）。**R1–R14 CI** 全 success（R14 `50452356312`）；**273–283 CI** 全 success（283 `acbc2b2`）；`9fd38e3` Windows CI FAIL = 旧 workspace 镜像（R15 已修）；**R15 CI** 推送后触发。
- **修复支线（均已提交，main）**：266–272 全部提交；**用户续期 130→160**，273 `6b914b1`、274 `0cdb580`、275 `060b2d6`、276 `44480ab`、277 `23d1f0f`、278 `b6a384e`、279 `47c70f1`/`f947c0c`、280 `7f62954`、281 `08c5659`（核对 R13 DAP；`dap 49→50`；删 277 条）、**282 `c73f882`**（核对 R14 字段级/部分 move 的 DAP 显示；`dap 50→51`，+1；仅测试）已提交；283 `acbc2b2` 已提交；284 WIP 观察中（`dist/package.ps1`/`.github/workflows/release.yml`，不碰）。Lead 另有编辑器/驱动库/规划/目录改名/文档迁入项目仓提交（`94cbf05`/`9fd38e3`/`fcf432d`/`4e66088` 等），不要覆盖。
- **待修清单**：277 条已由 281 核对删除；R15 无新增待修项（for-each 收口是主线继续项，已留 evidence）；镜像与桌面一致（`sync-workspace -Check` 通过）。
- **当前工作树**：主线 R15 已提交（`a22694e` + 状态提交）；修复 AI 283 已提交（`acbc2b2`）；284 WIP 观察中（`dist/package.ps1`/`.github/workflows/release.yml`，不碰）；Lead 迁移 `9fd38e3` + 文档 `fcf432d`/`4e66088` 已提交。
- **边界**：**Gate-L 未过、无发布**；剩余 P0 = GAP-03/07/25；GAP-28 🟡 部分；诊断码 **100**。

## 二、下一步

- **主线 AI（自动下一轮）**：**R16/40**——**P0 GAP-03 第三刀**（候选：`Shared<T>` 支持纯数据枚举（`Color`/`Msg`/`Option<i64>`/`Result` 等「聚合」；23 §4.6 SYN-3；先核 checker `shared_value_ok`/lower `VolatileRead/Write`/codegen 与 QEMU 回归）或 `Vec` 元素级 move / 条件分支流敏感部分 move；线程/`SpinLock`/`Mutex`/`Once`/SMP/litmus/HB 借用/优先级/锁序/非 x86 ISR 需泛型或未定案形状时先出设计/OQ，不猜）；GL-11a 剩余（位域 OQ-U-05、const 泛型 OQ-U-06、`const fn` 长度位置）留 evidence/OQ；之后 GAP-07 → GAP-25 → GL-11b/c/d → GL-11f–k → GL-08/09/10/手册/契约；按台账推进。
- **修复 AI**：续期窗口 30 轮继续待修清单；只修支线，不碰主线 core。
- **Lead/用户**：合并/统一门以 GitHub 为准；对外只写“开发中 / Gate-L 未过 / 未发布”。
- **注意**：同一时间只一个全量门；发现修复 AI/Lead WIP 编译/测试不过时不要跑全量门；跑前看进程；改 `.ps1` 后保留 BOM（P-15）。

## 三、本轮（主线 R15）新增/改动文件

- 代码：`crates/l-hir/src/check.rs`（`HirStmt::ForEach` 的 `Some(e)`：`is_copy` 检查 → `E-UNSUPPORTED` + help；仍绑定循环变量）；`crates/l-frontend/tests/grammar_contract.rs`（迁移兼容：05 改读 `设计文档/05-语法完整文法.md`）。
- 测试：`crates/lanc/tests/foreach_ownership.rs`（新，3 项）。
- 文档：`docs/l9.5/gap-03-foreach-ownership-2026-12-19.md`（新）、`docs/l9.5/mainline-40-rounds-2026-12-19.md`；`KNOWN_PITFALLS.md` P-31；`设计文档/` 05/17/21/22、`规划清单/` 三环/交接、手册 §5.3；`HANDOFF.md`、`status/manifest.json`。
