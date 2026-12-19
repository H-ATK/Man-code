# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> **位置（2026-12-19）**：本清单在 `Man语言开发\规划清单\Man交接清单.md`；旧 Desktop 根路径与 `workspace/planning` 镜像已失效。设计文档在 `Man语言开发\设计文档\`；`workspace/` 只留恢复清单/脚本/README；恢复时随项目仓 clone。
> **战略（ED-54/ED-55/ED-56，2026-12-19）**：全栈自持+开源开放 → 全栈产品线全部开发完、初具雏形且稳定后 → BOMB-01 全栈炸弹 → 野蛮生长；**Man System（系统版）+ Man-App（应用版，Pure 系统应用）双版本**；保留 MIT/不锁定、Gate-L→Gate-E→Gate-S 开工前置（Gate 压缩执行）、安全红线、ED-53 顺序；见 `规划清单\全栈炸弹首发与野蛮生长.md`、`BOMB-01全栈首发清单.md`、`Man-App应用版路线.md`。**Gate-L 仍未过、无发布**。
> 当前更新：**2026-12-19 主线 40 轮 · R17/40（P0 GAP-03 第四刀：纯数据枚举/结构体的元素复制语义）完成**：提交 **`e51b518`**；官方门 **1424 / 629.5s / 门后孤儿 0**；R1–R16、273–285 CI 均 success（R17 CI pending，R18 回填）；**诊断码 100** 不变；下一轮 R18（P0 GAP-03 收尾/OQ 设计评审）自动开始。40 轮台账：`docs/l9.5/mainline-40-rounds-2026-12-19.md`。HANDOFF 只保留当前（旧稿归档 `Man本地文件\HANDOFF-archive-20261219.md`）。
> 文件名：`C:\Users\20823\Desktop\Man语言开发\规划清单\Man交接清单.md`（已入项目仓；无 workspace 镜像；已列入 `workspace/restore/workspace-manifest.json` 检查）。
> **双 AI 协作（用户 2026-12-19；`规划清单\Man语言-待修清单.md` 顶部「双 AI 简化规则」+ `AGENTS.md`）**：同仓库/同路径、**不拆 worktree、不新建交接文件**；**主线 AI 把“需要修”的功能直接写进 `规划清单\Man语言-待修清单.md` 原位置**（写前抢 `C:\Users\20823\Desktop\Man本地文件\ai-write.lock` 目录锁 → 重读 → 改 → 原子写 → 释放）；修复 AI 直接读、认领、修复、删除；**主线自己继续的留 evidence**；共享文件/提交/全量门同一时间只一个 AI；禁 `git add -A`、WIP 未清零禁 `github-sync.ps1`。

## 一、当前进行到哪一步

- **主线 40 轮（用户 2026-12-19：“继续。每轮结束后自动下一轮。直接开40轮”）**：当前 **R17/40 完成**；自动下一轮 = **R18/40**（P0 GAP-03 收尾/OQ 设计评审）。
  - **R17：P0 GAP-03 第四刀——纯数据枚举/结构体的元素复制语义**（`crates/l-hir/src/check.rs::element_copyable`；无新诊断码/关键字/EBNF/样本；只改 checker；lower/move_check/codegen/MIR 未改）：
    - R17 前：for-each/`v[i]`/`v[a..b]`/`vec_get` 用 `is_copy` 判复制安全；纯数据枚举（`Color`/`Msg`/`Option<i64>`）与含枚举结构体（`Wrap { m: Msg, k: [i64;2] }`）无堆所有权却因 `is_copy(Enum)=false` 被拒（`E-UNSUPPORTED`「不是 Copy」）；数组下标/`vec_set`/`vec_pop` 对纯数据枚举本来就可用——不一致。
    - R17 语义：`element_copyable` = `Copy` 或**无所有权纯数据聚合**（枚举/结构体/数组/元组逐字段递归；`CriticalSection` 特判拒绝；`String`/`Vec`/`Shared`/`Cap`/`Atomic`/`Volatile`/`Mmio` 及含它们的聚合 → false；引用/裸指针/fn/闭包 env Copy/dyn 因 `is_copy` 直接 true；深度 ≤16）。放行（按值复制）：`for x in xs`（`Vec`/数组/`&[T]`/`&[T;N]` 元素为 `Color`/`Msg`/`Option`/`Result`/`Wrap`/`[Color;2]` 等）、`v[i]` 读/写（`Vec`/`&Vec` 引用链；`v[0] = Color::Green` 可写，可变性/借用照常）、`v[a..b]` 切片（可下标/可 `for c in v[a..b]`）、`vec_get(v, i)`；**仍拒**：`Vec<String>`/`[String;2]`/`Vec<Vec<i64>>`/含 `String` 结构体 `Pair`/含 `String` 枚举 `Bad` 的 for-each/下标/切片/`vec_get`；**未扩展**：`vec_retain` 仍仅 Copy（`Vec<Color>` 仍 `E-UNSUPPORTED`）、`vec_sort`/`vec_contains`/`vec_position` 白名单不扩、`is_copy(Enum)` 仍 false；for-each 绑定只读拷贝（`let d = c` 可读；改写 `E-ASSIGN-IMMUTABLE`；`drop(纯数据枚举)` → `E-DROP-COPY`）。
    - **修正 R15/R16 边界**：R15/R16 证据中「枚举恒非 Copy 故 for-each 被拒」自 R17 起仅对含所有权元素成立；R15 `foreach_ownership.rs` 删 `Vec<Color>` 负例、R16 `shared_enum.rs` 的 `[Color;2]` for-each 改应通过（已在 R17 联动更新，均在 R17 提交内）。
  - **GAP-03 仍 🟡**：R14 字段级/部分 move ✅；R15 for-each 含所有权元素收口 ✅；R16 `Shared<T>` 纯数据枚举 ✅；R17 纯数据元素复制语义 ✅；剩余：线程/`SpinLock`/`Mutex`/`Once`/SMP/litmus/happens-before 借用/可睡 Mutex/优先级/锁序/非 x86 ISR；`Vec` owned 元素 move（`Vec<String>` 下标/for-each 仍拒；`vec_pop`/`vec_remove` 显式移出）；`Shared` 引用 T（需生命周期 → 先 OQ）；条件分支部分 move 流不敏感（R14 边界；需 drop flags + move_check 路径敏感）；泛型 move/Drop trait。**Gate-L 未过、无发布**；R18 起收尾/OQ。
  - 测试：新 `crates/lanc/tests/enum_elements.rs` **3 项**（正例运行：`Vec<Color>` 下标读/`v[0]=Color::Green`/`vec_get`/`v[0..2]`/`s[0]`/for-each Vec 与切片、`[Color;2]`、`Vec<Msg>`、`Vec<Option<i64>>`、`Wrap` 数组/`Vec<Wrap>`/`vec_get`、for-each 内 `let d = c`；7 个含所有权负例 → `E-UNSUPPORTED` +「不是 Copy」+ 点名类型；`vec_sort`/`vec_retain`/改写边界）；`foreach_ownership` 3/3、`shared_enum` 3/3（QEMU 5.17s）；precheck（240.8s）：`l-frontend` 66、`l-hir`+`l-borrow` 143 全过、`checks` 364+1 ignored + 18 系 = 417/1 ignored、clippy 0（626/1 ignored，44 行）；全仓 **1424**（确认：1421 + `enum_elements` 3）。
  - 证据：`docs/l9.5/gap-03-pure-data-elements-2026-12-19.md`、21 §267、台账；`KNOWN_PITFALLS` P-33（P-31/P-32 加 R17 注）；`设计文档/` 05/17/22、`规划清单/` 三环、手册 §5.3/§9.x；R13–R16 证据保留（R15/R16 已加 R17 注）。
  - 门/孤儿：**官方门 exit 0 / 1424 passed / 0 failed / 6 ignored / 111 行 / 629.5s / `QUALITY GATE PASSED` / 门后孤儿 0**（`1113001` + R17；门中 `8365a7e`/`1807c7b`/`9c251d4`/`78683d2`/`275ef87` 文档/发布脚本，无 Cargo 代码/测试；代码/测试树一致；1424 = 1421 + `enum_elements` 3）。
  - 提交：**`e51b518`**（7 文件 +422/−33；状态提交紧随；R17 的 17/三环改动随 Lead `1807c7b`/`78683d2` 入库）；CI 推送后触发（pending；R18 回填）。**R1–R16 CI** 全 success（R16 `50456898780`）；**273–285 CI** 全 success（285 `9c251d4`）；**R17 CI** 推送后触发。
- **修复支线（均已提交，main）**：266–272 全部提交；**用户续期 130→160**，273 `6b914b1`、274 `0cdb580`、275 `060b2d6`、276 `44480ab`、277 `23d1f0f`、278 `b6a384e`、279 `47c70f1`/`f947c0c`、280 `7f62954`、281 `08c5659`、282 `c73f882`、283 `acbc2b2`、**284 `505805c`/`60d8a7d`/`96275a2`**（Windows full 进发布流程 + `MAN_COMMIT` + `package.ps1 -Commit/-LlvmBin` + SHA256SUMS 重建；release 实跑双绿）、**285 `9c251d4`**（§18.8 二次复核回填 + `publish-artifacts -UpdateSums`）已提交；286 WIP 观察中，不碰。Lead 另有编辑器/驱动库/规划/目录改名/文档迁入项目仓/ED-54/ED-55/ED-56 等文档提交（`94cbf05`/`9fd38e3`/`fcf432d`/`4e66088`/`58e6e6b`/`2363170`/`8365a7e` 等），不要覆盖。
- **待修清单**：277 条已由 281 核对删除；R17 无新增待修项（纯数据元素复制是主线继续项，已留 evidence）；新路径 `规划清单/Man语言-待修清单.md`。
- **当前工作树**：主线 R17 已提交（`e51b518` + 状态提交）；修复 AI 285 已提交；286 WIP 观察中；`规划清单/Man语言-待修清单.md` 有修复 AI WIP（未提交，不碰）。
- **边界**：**Gate-L 未过、无发布**；剩余 P0 = GAP-03/07/25；GAP-28 🟡 部分；诊断码 **100**。

## 二、下一步

- **主线 AI（自动下一轮）**：**R18/40**——**P0 GAP-03 收尾/OQ 设计评审**（R14–R17 已落；候选：为 `Shared<&T>` 生命周期/所有权、线程/`SpinLock`/`Mutex`/`Once`（需泛型 GL-04b）、`Vec` owned 元素 move/消费式 for-each、条件分支流敏感 move 出**设计/OQ**（登记 19 章 OQ-U-07..，不猜、不写半成品）；或选可验证增量如条件分支流敏感的部分 move 保守拒绝/`Shared` 字段 move 组合边界；GL-11a 剩余（位域 OQ-U-05、const 泛型 OQ-U-06、`const fn` 长度位置）留 evidence/OQ；之后 GAP-07 → GAP-25 → GL-11b/c/d → GL-11f–k → GL-08/09/10/手册/契约；按台账推进。
- **修复 AI**：续期窗口 30 轮继续待修清单；只修支线，不碰主线 core。
- **Lead/用户**：合并/统一门以 GitHub 为准；对外只写“开发中 / Gate-L 未过 / 未发布”。
- **注意**：同一时间只一个全量门；发现修复 AI/Lead WIP 编译/测试不过时不要跑全量门；跑前看进程；改 `.ps1` 后保留 BOM（P-15）。

## 三、本轮（主线 R17）新增/改动文件

- 代码：`crates/l-hir/src/check.rs`（新 `element_copyable`；for-each、`Vec` 下标两处、切片、`vec_get` 共 5 处判定/文案）。
- 测试：`crates/lanc/tests/enum_elements.rs`（新，3 项）；`crates/lanc/tests/foreach_ownership.rs`（删 `Vec<Color>` 负例）；`crates/lanc/tests/shared_enum.rs`（`[Color;2]` for-each 改应通过）。
- 文档：`docs/l9.5/gap-03-pure-data-elements-2026-12-19.md`（新）、`docs/l9.5/gap-03-foreach-ownership-2026-12-19.md`/`gap-03-shared-enum-2026-12-19.md`（R17 注）、台账；`KNOWN_PITFALLS.md` P-33/P-31/P-32；`设计文档/` 05/17/21/22、`规划清单/` 三环/交接、手册；`HANDOFF.md`、`status/manifest.json`。
