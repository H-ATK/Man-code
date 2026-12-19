# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> **位置（2026-12-19）**：本清单在 `Man语言开发\规划清单\Man交接清单.md`；旧 Desktop 根路径与 `workspace/planning` 镜像已失效。设计文档在 `Man语言开发\设计文档\`；`workspace/` 只留恢复清单/脚本/README；恢复时随项目仓 clone。
> **战略（ED-54，2026-12-19）**：全栈自持+开源开放 → BOMB-01 全栈炸弹 → 野蛮生长；保留 MIT/不锁定、Gate-L→Gate-E→Gate-S 开工前置（Gate 压缩执行）、安全红线、ED-53 顺序；取消办公优先/P-O 优先门、先自用再市场、稳定/证据优先作为发射前置；P-O 并入炸弹；见 `规划清单\全栈炸弹首发与野蛮生长.md`。**Gate-L 仍未过、无发布**。
> 当前更新：**2026-12-19 主线 40 轮 · R16/40（P0 GAP-03 第三刀：`Shared<T>` 纯数据枚举）完成**：提交 **`6ec6da9`**；官方门 **1421 / 398.2s / 门后孤儿 0**；R1–R15、273–284 CI 均 success（R16 CI pending，R17 回填）；**诊断码 100** 不变；下一轮 R17（P0 GAP-03 下一刀/收尾）自动开始。40 轮台账：`docs/l9.5/mainline-40-rounds-2026-12-19.md`。HANDOFF 只保留当前（旧稿归档 `Man本地文件\HANDOFF-archive-20261219.md`）。
> 文件名：`C:\Users\20823\Desktop\Man语言开发\规划清单\Man交接清单.md`（已入项目仓；无 workspace 镜像；已列入 `workspace/restore/workspace-manifest.json` 检查）。
> **双 AI 协作（用户 2026-12-19；`规划清单\Man语言-待修清单.md` 顶部「双 AI 简化规则」+ `AGENTS.md`）**：同仓库/同路径、**不拆 worktree、不新建交接文件**；**主线 AI 把“需要修”的功能直接写进 `规划清单\Man语言-待修清单.md` 原位置**（写前抢 `C:\Users\20823\Desktop\Man本地文件\ai-write.lock` 目录锁 → 重读 → 改 → 原子写 → 释放）；修复 AI 直接读、认领、修复、删除；**主线自己继续的留 evidence**；共享文件/提交/全量门同一时间只一个 AI；禁 `git add -A`、WIP 未清零禁 `github-sync.ps1`。

## 一、当前进行到哪一步

- **主线 40 轮（用户 2026-12-19：“继续。每轮结束后自动下一轮。直接开40轮”）**：当前 **R16/40 完成**；自动下一轮 = **R17/40**（P0 GAP-03 下一刀/收尾）。
  - **R16：P0 GAP-03 第三刀——`Shared<T>` 纯数据枚举**（`crates/l-hir/src/check.rs::shared_value_ok`；无新诊断码/关键字/EBNF/样本；lower/codegen/MIR 未改）：
    - R16 前：`shared_new(Color::Red)` 报 `E-UNSUPPORTED`（「只支持可 Copy 的纯数据 T（标量/裸指针/Copy 结构体/数组/元组）」）；`shared_value_ok` 无 `TyData::Enum` 臂。v1 `is_copy(Enum)=false` 只是防复制丢变体；纯数据枚举无堆所有权（读整值/写整值替换），判据应是「递归纯数据」而非 Copy 标签。
    - R16 语义：`Shared<T>` 允许 `Color`（unit）、`Msg { Idle, Move(i64), Pair(i64,i64) }`、`Option<i64>`、`Result<i64,u8>`、嵌套枚举载荷（`Outer::C(Color)`/`Outer::M(Msg)`）、结构体含枚举+数组（`Wrap`）、枚举数组 `[Color;2]`；`shared_read` 整值 volatile load / `shared_write` 整值 volatile store（IR `load/store volatile %enum.N`、结构体 `%struct.N`）；`Shared<T>` 仍非 Copy、仍需 `&CriticalSection` 令牌；无令牌/错写/错读仍 `E-TYPE-MISMATCH`；枚举在 Shared 外仍非 Copy（R15 for-each 仍拒 `[Color;2]`）；**仍拒绝**含 `String`/`Vec`/引用/`Atomic`/`CriticalSection` 载荷的枚举（递归）、结构体/数组含此类枚举、`Shared<&T>`、`Shared<CriticalSection>`；文案/help 更新「纯数据 T（标量/裸指针/结构体/数组/元组/枚举；递归不含引用/String/Vec/Atomic/令牌）」。
    - 注意：`Option::Some(7i64)` 无上下文 `E-INFER-AMBIGUOUS`（用返回 `Option<i64>` 的 helper 或写 `Option::None`）；运行时只能 QEMU（宿主 user-mode `cli` → 非零退出）；枚举 `let b = a` 在 move 层因 `needs_drop(Enum)=false` 仍是位拷贝（v1 既有语义，与 Shared 无关）。
  - **GAP-03 仍 🟡**：R14 字段级/部分 move ✅；R15 for-each 非 Copy 收口 ✅；R16 `Shared<T>` 纯数据枚举 ✅；剩余：线程/`SpinLock`/`Mutex`/`Once`/SMP/litmus/happens-before 借用/可睡 Mutex/优先级/锁序/非 x86 ISR；`Vec` 元素级 move 全建模（现为拒绝 + `vec_pop`/`vec_remove` 显式移出）；`Shared` 引用 T（`Shared<&T>` 仍拒；需生命周期 → 先 OQ，不猜）；条件分支部分 move 流不敏感（R14 边界）；泛型 move/Drop trait。**Gate-L 未过、无发布**；R17 起继续 P0 GAP-03。
  - 测试：新 `crates/lanc/tests/shared_enum.rs` **3 项**（`--check`+`--emit-ir` 断言 `load volatile %enum.`/`%struct.`/`pushfq`/`popfq` + 令牌门控/错写/错读/for-each 仍非 Copy；8 个非纯数据负例 → `E-UNSUPPORTED` +「纯数据」+ 点名类型；QEMU 实跑 Color/Msg/Wrap/Option/Result/`[Color;2]`/Outer 读写一致 → 串口 `BLE`、QEMU 存活，5.21s）；定向 3/3；precheck（206.9s：`l-frontend` 66、`l-hir`+`l-borrow` 143 全过、`checks`+17 系 414/1 ignored、clippy 0；合计 623/1 ignored，43 行）；全仓 **1421**（确认：1418 + `shared_enum` 3）。
  - 证据：`docs/l9.5/gap-03-shared-enum-2026-12-19.md`、21 §266、台账；`KNOWN_PITFALLS` P-32；`设计文档/` 23 §4.6 SYN-3、22 GAP-03、17、`规划清单/` 三环、手册 §9.5；R13–R15 证据保留。
  - 门/孤儿：**官方门 exit 0 / 1421 passed / 0 failed / 6 ignored / 110 行 / 398.2s / `QUALITY GATE PASSED` / 门后孤儿 0**（`505805c` + R16；门中 `58e6e6b`/`60d8a7d`/`2363170`/`96275a2` 文档/release.yml，无 Cargo 代码/测试；代码/测试树一致；1421 = 1418 + `shared_enum` 3）。
  - 提交：**`6ec6da9`**（5 文件 +651/−12；状态提交紧随）；CI 推送后触发（pending；R17 回填）。**R1–R15 CI** 全 success（R15 `50455563304`）；**273–284 CI** 全 success（284 `505805c`/`60d8a7d`/`96275a2`）；**R16 CI** 推送后触发。
- **修复支线（均已提交，main）**：266–272 全部提交；**用户续期 130→160**，273 `6b914b1`、274 `0cdb580`、275 `060b2d6`、276 `44480ab`、277 `23d1f0f`、278 `b6a384e`、279 `47c70f1`/`f947c0c`、280 `7f62954`、281 `08c5659`（核对 R13 DAP；`dap 49→50`；删 277 条）、282 `c73f882`（核对 R14 字段级/部分 move 的 DAP 显示；`dap 50→51`，+1；仅测试）、283 `acbc2b2`（`lanc test --help/-h` + 回归；`test_cmd 19→20`；+1）、**284 `505805c`**（Windows full 进发布流程 + `MAN_COMMIT` + `package.ps1 -Commit/-LlvmBin`；本地快照 full 149.6MB 干净 PATH 通过）已提交；285 WIP 观察中，不碰。Lead 另有编辑器/驱动库/规划/目录改名/文档迁入项目仓/ED-54 等文档提交（`94cbf05`/`9fd38e3`/`fcf432d`/`4e66088` 等），不要覆盖。
- **待修清单**：277 条已由 281 核对删除；R16 无新增待修项（`Shared` 纯数据枚举是主线继续项，已留 evidence）；镜像与桌面一致（旧镜像已删；新路径 `规划清单/Man语言-待修清单.md`）。
- **当前工作树**：主线 R16 已提交（`6ec6da9` + 状态提交）；修复 AI 284 已提交；285 WIP 观察中；Lead 文档 `规划清单/全栈炸弹首发与野蛮生长.md`/`BOMB-01全栈首发清单.md`/ED-54/ED-55 已提交（`58e6e6b`/`2363170`）；不要覆盖。
- **边界**：**Gate-L 未过、无发布**；剩余 P0 = GAP-03/07/25；GAP-28 🟡 部分；诊断码 **100**。

## 二、下一步

- **主线 AI（自动下一轮）**：**R17/40**——**P0 GAP-03 下一刀/收尾**（候选：`Shared` 引用 T（`Shared<&T>` 需生命周期 → 先出 OQ，不猜）、`Vec` 元素级 move、条件分支流敏感部分 move、泛型 move/Drop trait；线程/`SpinLock`/`Mutex`/`Once`/SMP/litmus/HB 借用/可睡 Mutex/优先级/锁序需泛型 GL-04b/未定案形状 → 先出设计/OQ；非 x86 ISR 需目标 codegen）；GL-11a 剩余（位域 OQ-U-05、const 泛型 OQ-U-06、`const fn` 长度位置）留 evidence/OQ；之后 GAP-07 → GAP-25 → GL-11b/c/d → GL-11f–k → GL-08/09/10/手册/契约；按台账推进。
- **修复 AI**：续期窗口 30 轮继续待修清单；只修支线，不碰主线 core。
- **Lead/用户**：合并/统一门以 GitHub 为准；对外只写“开发中 / Gate-L 未过 / 未发布”。
- **注意**：同一时间只一个全量门；发现修复 AI/Lead WIP 编译/测试不过时不要跑全量门；跑前看进程；改 `.ps1` 后保留 BOM（P-15）。

## 三、本轮（主线 R16）新增/改动文件

- 代码：`crates/l-hir/src/check.rs`（`shared_value_ok` 加 `TyData::Enum` 递归载荷；`shared_new` 文案/help）。
- 测试：`crates/lanc/tests/shared_enum.rs`（新，3 项，含 QEMU `BLE`）。
- 文档：`docs/l9.5/gap-03-shared-enum-2026-12-19.md`（新）、`docs/l9.5/mainline-40-rounds-2026-12-19.md`；`KNOWN_PITFALLS.md` P-32；`设计文档/` 23/22/17/21、`规划清单/` 三环、手册 §9.5；`HANDOFF.md`、`status/manifest.json`。
