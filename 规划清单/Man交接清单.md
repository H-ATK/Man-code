# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> **位置（2026-12-19）**：本清单在 `Man语言开发\规划清单\Man交接清单.md`；旧 Desktop 根路径与 `workspace/planning` 镜像已失效。设计文档在 `Man语言开发\设计文档\`；`workspace/` 只留恢复清单/脚本/README；恢复时随项目仓 clone。
> **战略（ED-54/ED-55/ED-56，2026-12-19）**：全栈自持+开源开放 → 全栈产品线全部开发完、初具雏形且稳定后 → BOMB-01 全栈炸弹 → 野蛮生长；**Man System（系统版）+ Man-App（应用版，Pure 系统应用）双版本**；保留 MIT/不锁定、Gate-L→Gate-E→Gate-S 开工前置（Gate 压缩执行）、安全红线、ED-53 顺序；见 `规划清单\全栈炸弹首发与野蛮生长.md`、`BOMB-01全栈首发清单.md`、`Man-App应用版路线.md`。**Gate-L 仍未过、无发布**。
> 当前更新：**2026-12-19 主线 40 轮 · R18/40（`vec_retain` 纯数据元素放行 + GAP-03 剩余 OQ/关闭口径评审）完成**：提交 **`947e9c4`**；官方门 **1424 / 625.2s / 门后孤儿 0**；R1–R17、273–285 CI 均 success（R17 `9b3f3ec` ci `50458627326`；286 release `50459401938` failure 属修复 AI 域；R18 CI pending）；**诊断码 100** 不变；下一轮 R19（P0 GAP-03 剩余/OQ 裁决与可验证增量，或转 GAP-07）自动开始。40 轮台账：`docs/l9.5/mainline-40-rounds-2026-12-19.md`。HANDOFF 只保留当前（旧稿归档 `Man本地文件\HANDOFF-archive-20261219.md`）。
> 文件名：`C:\Users\20823\Desktop\Man语言开发\规划清单\Man交接清单.md`（已入项目仓；无 workspace 镜像；已列入 `workspace/restore/workspace-manifest.json` 检查）。
> **双 AI 协作（用户 2026-12-19；`规划清单\Man语言-待修清单.md` 顶部「双 AI 简化规则」+ `AGENTS.md`）**：同仓库/同路径、**不拆 worktree、不新建交接文件**；**主线 AI 把“需要修”的功能直接写进 `规划清单\Man语言-待修清单.md` 原位置**（写前抢 `C:\Users\20823\Desktop\Man本地文件\ai-write.lock` 目录锁 → 重读 → 改 → 原子写 → 释放）；修复 AI 直接读、认领、修复、删除；**主线自己继续的留 evidence**；共享文件/提交/全量门同一时间只一个 AI；禁 `git add -A`、WIP 未清零禁 `github-sync.ps1`。

## 一、当前进行到哪一步

- **主线 40 轮（用户 2026-12-19：“继续。每轮结束后自动下一轮。直接开40轮”）**：当前 **R18/40 完成**；自动下一轮 = **R19/40**（P0 GAP-03 剩余/OQ 裁决与可验证增量，或转 GAP-07）。
  - **R18-A（代码）：`vec_retain` 纯数据元素放行**（`crates/l-hir/src/check.rs` 的 `vec_retain` 门 `is_copy` → `element_copyable`；无新诊断码/关键字/EBNF/样本；lower/codegen/MIR 未改）：
    - R17 遗留：`vec_retain` 仍用 `is_copy`，`Vec<Color>`/`Vec<Wrap>` 报 `E-UNSUPPORTED`「只支持 Copy 元素」。
    - R18：`vec_retain(v, pred)` 放行纯数据枚举/结构体（谓词仍 `fn(T)->bool`；`Vec<Color>` 保留 Green、`Vec<Msg>` 保留 Move(5)、`Vec<Wrap>` 保留 `Wrap(Move(5),[1,2])` 运行正确；`Vec<String>`/`Vec<Bad>` 仍 `E-UNSUPPORTED`；`vec_sort`/`vec_contains`/`vec_position` 仍白名单不扩；`is_copy(Enum)` 仍 false；文案「`vec_retain` 只支持可复制纯数据元素（Copy 或纯数据枚举/结构体），`Vec<X>` 的元素不是 Copy」+ help 加「纯数据枚举/结构体可直接传谓词（R18）」）。
  - **R18-B（OQ/评审，不实现）**：GAP-03 剩余三块登记 **19 §4.11 OQ-U-07/08/09** + 设计评审 `docs/l9.5/gap-03-remaining-oq-2026-12-19.md`：
    - **OQ-U-07**：`Shared<&T>`/引用 T 与生命周期（GL-11b 前保持拒绝；`Shared<*mut T>` 为 v1 逃生口；GL-11b 后评审 `Shared<&'static T>` 最小形态）；
    - **OQ-U-08**：线程/`SpinLock`/`Mutex`/`Once`/SMP/litmus/HB 借用/优先级/锁序（前置用户泛型 GL-04b + 调度器/线程层 + SMP AP/litmus + 并发效果分析；GL-04b 前不写半成品 API）；
    - **OQ-U-09**：`Vec` owned 元素 move/消费式 for-each/条件分支流敏感 move（tombstone/drop flags + 路径敏感 move_check；D63 修订；短期保持显式 `vec_pop`/`vec_remove` 与 flow-insensitive 边界）；
    - **GAP-03 关闭口径审计→仍 🟡**：ISR-1/2 `'static` 深层约束、ISR-4 可睡/优先级/锁序、ISR-8(b)、SYN-4..7、HB/SMP/litmus、`Shared` 引用/owned 聚合、`Vec` owned move/条件流敏感未闭环；P-34 记录「不可凭实现猜」与规避；23 §4.6 加 R18 OQ 指针。
  - **GAP-03 仍 🟡**：R14 字段级/部分 move ✅；R15 for-each 含所有权元素收口 ✅；R16 `Shared<T>` 纯数据枚举 ✅；R17 纯数据元素复制语义 ✅；R18 `vec_retain` 纯数据放行 + OQ 登记/关闭口径 ✅（不关闭）；剩余见 OQ-U-07/08/09 + ISR 剩余。
  - 测试：`enum_elements.rs` 正例加 `vec_retain(rc,is_green)`/`vec_retain(rw,keep_w)`（返回码 18–21）、负例加 `Vec<Bad>` retain、第 3 测试移除 vec_retain 拒绝子例；`checks.rs` 的 `vec_retain` 负例断言改「只支持可复制纯数据元素」；定向 `enum_elements` **3/3**（2.09s）、`checks::vec_retain_and_swap_remove_run_and_borrow` **1/1**；precheck 626/1 ignored（285.1s；clippy 0）；全仓 **1424**（确认：R17 1424 + 0 新测试）。
  - 证据：`docs/l9.5/gap-03-remaining-oq-2026-12-19.md`、19 §4.11、21 §268、台账；`KNOWN_PITFALLS` P-34（+P-33 R18 注）；`设计文档/` 17/22/23、`规划清单/` 三环、手册（vec_retain）；R17 证据/21 §267 加 R18 注。
  - 门/孤儿：**官方门 exit 0 / 1424 passed / 0 failed / 6 ignored / 111 行 / 625.2s / `QUALITY GATE PASSED` / 门后孤儿 0**（`f3b0dc5` + R18；门中 `f480ce7`（286 Inno full，无 Cargo）/`7472432`（ED-58 文档；含 R18 的 17/三环改动）；代码/测试树一致；1424 = R17 1424 + 0 新测试）。
  - 提交：**`947e9c4`**（7 文件 +87/−27；状态提交紧随；19 §4.11 在 commit1；R18 的 17/三环改动随 Lead `7472432` 入库）；CI 推送后触发（pending；R19 回填）。**R1–R17 CI** 全 success（R17 `9b3f3ec` ci `50458627326`/release `50458627325`、`f3b0dc5` `50458641960`）；**273–285 CI** 全 success（285 `9c251d4`；**286 `f480ce7` ci success / release `50459401938` failure 待修复 AI 处理**）；**R18 CI** 推送后触发。
- **修复支线（均已提交，main）**：266–272 全部提交；**续期 130→160**：273–283 已提交；**284 `505805c`/`60d8a7d`/`96275a2`**（Windows full 发布 + `MAN_COMMIT` + `package.ps1 -Commit/-LlvmBin` + SHA256SUMS 重建；release 实跑双绿）；**285 `9c251d4`**（§18.8 二次复核回填 + `publish-artifacts -UpdateSums`）；**286 `f480ce7`**（Inno full 安装器；ci success / release `50459401938` failure）；287 WIP 观察中，不碰。Lead 另有编辑器/驱动库/规划/目录改名/文档迁入项目仓/ED-54/ED-55/ED-56/ED-57 等文档提交（`94cbf05`/`9fd38e3`/`fcf432d`/`4e66088`/`58e6e6b`/`2363170`/`8365a7e`/`1807c7b`/`78683d2`/`275ef87` 等），不要覆盖。
- **待修清单**：277 条已由 281 核对删除；R18 无新增待修项（OQ/纯数据放行是主线继续项，已留 evidence）；新路径 `规划清单/Man语言-待修清单.md`。
- **当前工作树**：主线 R18 已提交（`947e9c4` + 状态提交）；修复 AI 286 已提交；287 WIP 观察中（`规划清单/Man语言-待修清单.md` 有 WIP，不碰）。
- **边界**：**Gate-L 未过、无发布**；剩余 P0 = GAP-03/07/25；GAP-28 🟡 部分；诊断码 **100**。

## 二、下一步

- **主线 AI（自动下一轮）**：**R19/40**——**P0 GAP-03 剩余/OQ 裁决与可验证增量**（R14–R18 已落；剩余三块已登记 OQ-U-07/08/09（`Shared<&T>`/生命周期；线程锁/SMP/HB（前置 GL-04b）；`Vec` owned move/消费式 for-each/条件分支流敏感（drop flags+路径敏感））——R19 可继续挑**不依赖 OQ 的可验证增量**（`Shared` 与字段 move/`for-each`/`vec_retain` 组合边界测试、`Vec<Shared<T>>`/`Shared<Wrap>` 字段/return/嵌套 drop/move 审计、`vec_retain` 后 `Vec<Wrap>` 元素完整性、`E-DROP-COPY`/`E-USE-AFTER-MOVE` 一致性），或按台账/用户裁决**转 GAP-07**（OQ-U-07/08/09 留待 GL-11b/GL-04b/后续）；GL-11a 剩余（位域 OQ-U-05、const 泛型 OQ-U-06、`const fn` 长度位置）留 evidence/OQ；之后 GAP-07 → GAP-25 → GL-11b/c/d → GL-11f–k → GL-08/09/10/手册/契约；按台账推进。
- **修复 AI**：续期窗口 30 轮继续待修清单；只修支线，不碰主线 core。
- **Lead/用户**：合并/统一门以 GitHub 为准；对外只写“开发中 / Gate-L 未过 / 未发布”。
- **注意**：同一时间只一个全量门；发现修复 AI/Lead WIP 编译/测试不过时不要跑全量门；跑前看进程；改 `.ps1` 后保留 BOM（P-15）。

## 三、本轮（主线 R18）新增/改动文件

- 代码：`crates/l-hir/src/check.rs`（`vec_retain` 门 `is_copy` → `element_copyable`；文案/help）。
- 测试：`crates/lanc/tests/enum_elements.rs`（正例加 `vec_retain`、负例加 `Vec<Bad>` retain、移除 vec_retain 拒绝子例）；`crates/lanc/tests/checks.rs`（retain 负例断言文案）。
- 文档：`docs/l9.5/gap-03-remaining-oq-2026-12-19.md`（新，OQ/关闭口径评审）、`docs/l9.5/gap-03-pure-data-elements-2026-12-19.md`（R18 注）、台账；`KNOWN_PITFALLS` P-34/P-33；`设计文档/` 19 §4.11、23 §4.6、22、17、21 §268；`规划清单/` 三环、交接；手册（vec_retain）；`HANDOFF.md`、`status/manifest.json`。
