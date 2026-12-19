# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> **位置（2026-12-19）**：本清单在 `Man语言开发\规划清单\Man交接清单.md`；旧 Desktop 根路径与 `workspace/planning` 镜像已失效。设计文档在 `Man语言开发\设计文档\`；`workspace/` 只留恢复清单/脚本/README；恢复时随项目仓 clone。
> **战略（ED-54..ED-60，2026-12-19）**：全栈自持+开源开放 → 全栈产品线全部开发完、初具雏形且稳定后 → BOMB-01 全栈炸弹 → 野蛮生长；**Man System（系统版）+ Man-App（应用版，Pure 系统应用）双版本**；保留 MIT/不锁定、Gate-L→Gate-E→Gate-S 开工前置（Gate 压缩执行）、安全红线、ED-53 顺序；见 `规划清单\全栈炸弹首发与野蛮生长.md`、`BOMB-01全栈首发清单.md`、`Man-App应用版路线.md`。**Gate-L 仍未过、无发布**。
> 当前更新：**2026-12-19 主线 40 轮 · R30/40（GAP-02 补漏 / GL-09 借用健全性：移动即写——调用实参/聚合/`box_new`/`vec_push`/`return` 的移动点与活跃借用冲突）完成**：提交 **`41f1cbc`**（+状态提交）；官方门 **1458 / 598.7s / 门后孤儿 0**；R1–R29、273–295 系列 CI 基本 success（R28 `929fe9c` ci/release success；R29 `928cf33` ci `50484660381` success / release `50484660166` in_progress；294 `07b65c2` ci `50483963935` success + 批准 `4a9018e`；295 `2586e1c` ci `50484885634` in_progress / release `50484885649` pending；R30 CI pending）；**诊断码 100** 不变；测试 **1458**（R29 1455 + `move_borrow` 2 + 修复 AI 295 dap 1）；下一轮 R31（GAP-03 下一刀含堆 enum 的 `needs_drop`/move/drop；或 GAP-07 第四刀；或 GAP-25；或 GL-11c 剩余 HashMap/async/TLS；或 GL-11a 剩余）自动开始。40 轮台账：`docs/l9.5/mainline-40-rounds-2026-12-19.md`。
> 文件名：`C:\Users\20823\Desktop\Man语言开发\规划清单\Man交接清单.md`（已入项目仓；无 workspace 镜像；已列入 `workspace/restore/workspace-manifest.json` 检查）。
> **双 AI 协作（用户 2026-12-19；`规划清单\Man语言-待修清单.md` 顶部「双 AI 简化规则」+ `AGENTS.md`）**：同仓库/同路径、**不拆 worktree、不新建交接文件**；**主线 AI 把“需要修”的功能直接写进 `规划清单\Man语言-待修清单.md` 原位置**（写前抢 `C:\Users\20823\Desktop\Man本地文件\ai-write.lock` 目录锁 → 重读 → 改 → 原子写 → 释放）；修复 AI 直接读、认领、修复、删除；**主线自己继续的留 evidence**；共享文件/提交/全量门同一时间只一个 AI；禁 `git add -A`、WIP 未清零禁 `github-sync.ps1`。

## 一、当前进行到哪一步

- **主线 40 轮（用户 2026-12-19：“继续。每轮结束后自动下一轮。直接开40轮”）**：当前 **R30/40 完成**；自动下一轮 = **R31/40**（GAP-03 下一刀 / GAP-07 第四刀 / GAP-25 / GL-11c 剩余 / GL-11a 剩余）。
  - **R30：GAP-02 补漏 / GL-09 借用健全性——移动即写**（R27–R29 GAP-07 后回到 P0 借用健全性；R30 前 borrow 只在 `let t=s`（`Rvalue::Use`）/`drop`/`box_take`/`vec_free` 按移动/写检查；**调用实参 `take(s)`、结构体/数组聚合 `H(s,…)`/`[s,…]`、`box_new(s)`、`vec_push(v,s)`（owned 元素）、`return s`** 只按共享读——实测 `let r=&s; take(s); use r` 等 5 类绕过「无法移动」（悬垂借用））。改动面：**仅 `l-borrow/src/check.rs`**（`operand_moves`：`Copy/Move(place)` 且根局部 `needs_drop` → 移动，纯数据仍复制读；`check_move_place`：`make_probe(place, Mut)` 与活跃事实 → `E-BORROW-CONFLICT`「无法移动 `{place}`：它正被 `{borrow}` 借用」；`check_move_or_read_operand`；`check_reads_in_rvalue` 增 `Call`/`Aggregate`/`BoxNew` 臂，`VecPush`/`VecSet`/`VecInsert` 的 value 与 `Terminator::Return` 改走移动检查）；HIR/MIR/codegen 未改；无新诊断码（100）/关键字/EBNF（65）/样本；无 std crate。
    - **NLL（R23/R24）**：借用最后使用后可移动（`let r=&s; let x=r as &str; use x; take(s)` 合法）；未使用借用/`if` 作用域结束/字段拆分不误报；`&mut` 期间移动/赋值移动/整结构体借用时移动字段冲突。
    - **GAP-02 关闭状态如实**：GAP-02 已于第 138 轮关闭（42 例）；R30 是**移动点补漏/加固**（记为 GAP-02 补漏 + GL-09 借用健全性；不写成 GAP-03——GAP-03 是内存模型/原子/ISR）。
    - **仍不做/边界**：含堆载荷 enum 的 move/drop 追踪（`needs_drop(Enum)` 仍 false——`Msg::Text(s)` 不参与）；`*r` 通过引用移动；闭包捕获 owned；`Vec<Box<T>>` 等容器 owned 元素细节；`Box` 字段部分移动保守策略。
  - **测试**：新 `crates/lanc/tests/move_borrow.rs` **2 项**（2.16s）：`move_after_last_borrow_use_is_allowed`（正向 9 组、`--check`+`--run` 0：NLL 最后使用后 `take(s)`；借用未使用直接 `take`；`if` 作用域后 `take`；`H(s4,…)` 聚合；字段移动而 `&h2.a` 活跃；`Vec<String>` `vec_push`；`Box<String>` `box_new`；`take2(string_from("h"), string_from("i"))`；`Vec<i64>` 推入/`vec_len`）；`moving_owned_value_while_borrowed_is_rejected`（8 负例：`take(s)`、`vec_push(v,s)`、`box_new(s)`、`H(s,…)`、`[s,…]`、赋值 `t=s`、`&mut s` 后 `take(s)`、整结构体借用时移动 `h.b` → `E-BORROW-CONFLICT`+needle）；`move_borrow` **2/2**；回归 `checks` 364、`nll` 2、`nll_driver` 3、`borrow_soundness` 42、`box_heap` 5、`user_ptr` 3、`user_copy` 2、`user_range` 2、`shared`/`shared_enum`/`field_moves`/`foreach_ownership`/`enum_elements`/`dyn_storage` 全过；tests 1455→**1457**（+修复 AI 295 dap 1 = **1458**）；precheck 236.8s：`l-frontend` 66、`l-types` 50、`l-hir`+`l-borrow` 143、`clippy` 0、`checks` 364 + `nll` 2 + `nll_driver` 3 + `borrow_soundness` 42 + `move_borrow` 2 + `box_heap` 5 + `user_ptr` 3 + `user_copy` 2 + `user_range` 2 + 18 系 57 = 482/1 ignored → **741/1 ignored**（57 行）；官方门 **exit 0 / 1458 passed / 0 failed / 6 ignored / 118 行 / 598.7s / `QUALITY GATE PASSED` / 门后孤儿 0**（`2586e1c`+R30；门中 `4a9018e` 仅 294 批准文档+待修清单，无 Cargo；代码/测试树一致；1458 = 1457 + 295 dap 1）；提交 `41f1cbc`（+状态提交）；R30 CI 推送后触发（pending）。
  - **GAP-02 / GL-09 现状（R30 后）**：GAP-02 已关闭（R138 42 例）+ R30 移动点补漏（5 个绕过关闭；`tests/move_borrow.rs` 2 项）；**仍缺**含堆 enum 的 needs_drop/move/drop、`*r` 移动、闭包捕获 owned、容器 owned 元素细节；GL-09 仍 🟡（P0 GAP-03/07/25 未关）。
  - **GAP-07 / GL-04d 现状（R29 后）**：🟡（R27 类型层 + R28 拷贝边界 + R29 范围算术/fail-closed：`UserPtr`/`UserSlice` 可构造/取地址/`.len`/Copy；`user_copy_in/out` 显式安全拷贝（`min` 夹取 + 纯数据元素 + 必须 `unsafe` + 范围算术 fail-closed）；`user_ptr_in_range`/`user_slice_in_range` 纯算术预检）；**仍缺** 映射/权限/页表/故障处理/`validate`/EFAULT/TOCTOU/Cap 撤销/派生/MMIO 解映射/在途 DMA/跨包域/syscall 边界/`read_checked`/32 位目标/重叠检测/其他架构上限。
  - **GL-11c / GAP-30 现状（R26 后）**：🟡（`Box` 可装 owned 类型；`box_new`/`Box::new`/`box_take`；`*b` 读写；`&*b`/`&mut *b`；`b.field`（Copy 字段）；元素 drop glue + 外壳 free；struct 字段/数组/参数/返回；`#[no_alloc]`/ISR 计分配）；**仍缺** `box_set`/非 Copy `*b=`、`Box<dyn Trait>`、模式解构、`HashMap`、完整 std、async/事件循环、TLS/threads、core/alloc/std crate。
  - **GL-11b/GAP-29 现状（R24 后）**：🟡 主体可用（NLL 第一刀 + 驱动风格回归/引用绑定重赋值）；仍缺返回借用传播、Index·Deref 精确路径、真实内核/硬件跑测、GL-11d。
  - **GL-11a/GAP-28 现状（R22 后未变）**：const 读取/运算/浮点/`as`/静态聚合/枚举/数组长度/断言/布局内建/寄存器布局/内建泛型长度；`const fn` 最小+循环/赋值+有界递归+数组下标读/数组 for-each+结构体字段读+`match` 表达式；**仍缺**位域（OQ-U-05）、const 泛型（OQ-U-06，依赖 GL-04b）、`const fn` 长度位置、字符串/非零指针静态初值、枚举 `==`、`const fn` `unsafe`。
  - **P0 GAP-03 现状（R18 后未变）**：R14–R18 已落字段级/部分 move、for-each 所有权、`Shared<T>` 纯数据枚举、纯数据元素复制、`vec_retain`；OQ-U-07/08/09 未决；仍 🟡。
  - 门/孤儿：**官方门 exit 0 / 1458 passed / 0 failed / 6 ignored / 118 行 / 598.7s / `QUALITY GATE PASSED` / 门后孤儿 0**；提交：**`41f1cbc`**（5 文件 +392/−6；+状态提交）；CI 推送后触发（pending；R31 回填）。**Gate-L 未过、无发布**；P0 = GAP-03/07/25。
- **修复支线（均已提交，main）**：273–295 已提交（…291 `5515ee9`+回填 `78b59cd`；292 `7acaf0e`+回填 `04df285`；293 `67d21a2`+回填 `0ea1275`；294 `07b65c2` 设计稿 + 批准 `4a9018e`（A1+A2 待实现）；295 `2586e1c` DAP evaluate frameId 语义收紧，dap 61→62；Lead 独立复核 `742752d`）；296 WIP 观察中，不碰。Lead 另有 ED-54..ED-60 等文档提交。
- **待修清单**：277 条已由 281 核对删除；287–295 回填；R30 无新增待修项；新路径 `规划清单/Man语言-待修清单.md`。
- **当前工作树**：主线 R30 已提交（`41f1cbc` + 状态提交）；修复 AI 296 WIP 与 Lead 文档 WIP 观察中，不碰；`dist/linux/__pycache__/` 已不在工作树。
- **边界**：**Gate-L 未过、无发布**；剩余 P0 = GAP-03/07/25；GAP-28/29/30/07 🟡 部分；诊断码 **100**。

## 二、下一步

- **主线 AI（自动下一轮）**：**R31/40**——**GAP-03 下一刀**（含堆载荷 enum 的 `needs_drop` + move/drop 追踪，可关闭 `Msg::Text(String)` 类；或 `*r` 通过引用移动/闭包捕获 owned/容器 owned 元素细节）；或 **GAP-07 第四刀**（`validate`/EFAULT 返回协议或 Cap 撤销/派生 OQ + 最小可验证 `E-CAP-REVOKED`/epoch/`cap_derive`）；或 **GAP-25**（conformance 错编译/H2 stdout 差分/CI 证据）；或 **GL-11c 剩余**（HashMap 评估/第一刀、async/事件循环、TLS/threads）；或 GL-11a 剩余；之后 P0 GAP-03/07/25 → GL-11c → GL-11d/GL-11f–k → GL-08/09/10/手册/契约；按台账推进。
- **修复 AI**：续期窗口 30 轮继续待修清单；只修支线，不碰主线 core；295 已提交（`2586e1c`）；294 设计稿待 Lead/用户裁决。
- **Lead/用户**：合并/统一门以 GitHub 为准；对外只写“开发中 / Gate-L 未过 / 未发布”；294 设计稿（`lanc test` 断言 OQ-22 A1/A2）待裁决。
- **注意**：同一时间只一个全量门；发现修复 AI/Lead WIP 编译/测试不过时不要跑全量门；跑前看进程；改 `.ps1` 后保留 BOM（P-15）；precheck 清单要含 `checks`/`nll`/`nll_driver`/`borrow_soundness`/`move_borrow`/`box_heap`/`user_ptr`/`user_copy`/`user_range`/`l-types`；`dap` 由门覆盖（并发时可能抖动，单独复跑确认）。

## 三、本轮（主线 R30）新增/改动文件

- 代码：仅 `crates/l-borrow/src/check.rs`（`operand_moves`/`check_move_place`/`check_move_or_read_operand`；`check_reads_in_rvalue` 的 `Call`/`Aggregate`/`BoxNew`/`VecPush`/`VecSet`/`VecInsert`；`Terminator::Return`）。
- 测试：新 `crates/lanc/tests/move_borrow.rs`（2 项）。
- 文档：`docs/l9.5/gap-02-move-borrow-2026-12-19.md`（新）、10 章状态、17 GAP-02/进度、22 GAP-02、三环 GL-09、手册、21 §280、`KNOWN_PITFALLS` P-46；台账、`HANDOFF.md`、`status/manifest.json`、交接。
