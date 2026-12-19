# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> **位置（2026-12-19）**：本清单在 `Man语言开发\规划清单\Man交接清单.md`；旧 Desktop 根路径与 `workspace/planning` 镜像已失效。设计文档在 `Man语言开发\设计文档\`；`workspace/` 只留恢复清单/脚本/README；恢复时随项目仓 clone。
> **战略（ED-54..ED-60，2026-12-19）**：全栈自持+开源开放 → 全栈产品线全部开发完、初具雏形且稳定后 → BOMB-01 全栈炸弹 → 野蛮生长；**Man System（系统版）+ Man-App（应用版，Pure 系统应用）双版本**；保留 MIT/不锁定、Gate-L→Gate-E→Gate-S 开工前置（Gate 压缩执行）、安全红线、ED-53 顺序；见 `规划清单\全栈炸弹首发与野蛮生长.md`、`BOMB-01全栈首发清单.md`、`Man-App应用版路线.md`。**Gate-L 仍未过、无发布**。
> 当前更新：**2026-12-19 主线 40 轮 · R32/40（GAP-07 第四刀：`lanc audit unsafe` 用户地址边界账本 + OQ-U-10 Cap 撤销/派生协议设计）完成**：提交 **`fb3ca46`**（+状态提交）；官方门 **1467 / 539.7s / 门后孤儿 0**；**用户 2026-12-19 21:32“本轮结束后先暂停”→ 暂停中；R33 不自动开始（等用户恢复）**；R1–R31、273–298 系列 CI 基本 success（R31 `3203e52` ci/release success；297 `5d02d93` ci/release success + 收尾 `0759155`；298 `4705db6` ci success/release in_progress + 收尾 `2202efa`；R32 CI pending）；**诊断码 100** 不变；测试 **1465**（R31 1461 + `audit_cap` 2 + audit 单测 1 + 修复 AI 297 `test_cmd` 1）；下一轮 R33（GAP-25 / GAP-07 第五刀 / GL-11c 剩余 / GAP-03 细化 / GL-11a 剩余）自动开始。40 轮台账：`docs/l9.5/mainline-40-rounds-2026-12-19.md`。
> 文件名：`C:\Users\20823\Desktop\Man语言开发\规划清单\Man交接清单.md`（已入项目仓；无 workspace 镜像；已列入 `workspace/restore/workspace-manifest.json` 检查）。
> **双 AI 协作（用户 2026-12-19；`规划清单\Man语言-待修清单.md` 顶部「双 AI 简化规则」+ `AGENTS.md`）**：同仓库/同路径、**不拆 worktree、不新建交接文件**；**主线 AI 把“需要修”的功能直接写进 `规划清单\Man语言-待修清单.md` 原位置**（写前抢 `C:\Users\20823\Desktop\Man本地文件\ai-write.lock` 目录锁 → 重读 → 改 → 原子写 → 释放）；修复 AI 直接读、认领、修复、删除；**主线自己继续的留 evidence**；共享文件/提交/全量门同一时间只一个 AI；禁 `git add -A`、WIP 未清零禁 `github-sync.ps1`。

## 一、当前进行到哪一步

- **主线 40 轮（用户 2026-12-19：“继续。每轮结束后自动下一轮。直接开40轮”）**：当前 **R32/40 完成**；自动下一轮 = **R33/40**（GAP-25 / GAP-07 第五刀 / GL-11c 剩余 / GAP-03 细化 / GL-11a 剩余）。
  - **R32：GAP-07 第四刀——审计账本 + 撤销设计门**（R27–R29 新增的用户地址边界不在 `lanc audit unsafe` 账本；Cap 撤销/派生没有成文协议）。改动面：`crates/lanc/src/audit.rs`（`FunctionAudit` 增 `user_sites`（`Callee::UserPtrFrom|UserSliceFrom`，安全构造记入不强制理由）/`user_copy_sites`（`Callee::UserCopyIn|UserCopyOut`，必须 unsafe）；`Counts` 统一计数；`audit_program` 纳入含用户地址边界函数；`ok()=justified || (无 unsafe 块/unsafe fn/cap 构造/用户拷贝边界)`；audit.rs 单测 2→3）；`crates/lanc/src/main.rs`（`run_audit` 输出加列「用户地址 / 用户拷贝」；空账本提示改「没有函数使用 unsafe / 构造能力 / 用户地址边界」；缺理由错误含「用户拷贝边界」）；审计仍纯 HIR、`lanc audit` 仍只支持 `unsafe`；无新诊断码（100）/关键字/EBNF（65）/样本；无 std crate。
    - **规则**：`user_copy_in/out` 与 unsafe 块/`unsafe fn`/Cap 构造**同级**要求 `#[unsafe(reason = "...")]`（缺 → `E-UNSAFE-REASON`，退出码 1）；`user_ptr_from`/`user_slice_from` 是**安全构造**（范围校验在 `user_ptr_in_range`/`user_slice_in_range` 与 copy fail-closed），只记入账本、不强制理由（可 exit 0 且显示「用户地址 1」）；`user_copy_*` 在 `unsafe` 块内仍由 checker 强制（`E-UNSAFE-REQUIRED`）。
    - **OQ-U-10**（19 §4.12，**待用户/Lead 裁决，不实现**）：`cap_derive(&parent, rights)` 派生链/最小权限；`cap_revoke(cap)`/按域·任务批量撤销；**epoch 世代**+访问前校验 → 有定义失败（`E-CAP-REVOKED` 待登记）；在途 DMA/MMIO 解映射/任务重启；映射/权限/页表校验；验收与不做边界（现有 move 只保证"消费后同一句柄不可复用"，不是跨别名撤销；**不把未实现的撤销写成已实现**）。
    - **仍缺（GAP-07 🟡，P0）**：Cap 撤销/派生/epoch/`E-CAP-REVOKED`（OQ-U-10 待裁决）；页表/CR3/映射权限；`validate`/EFAULT/故障处理；TOCTOU；在途 DMA；MMIO 解映射；跨包域/链接分节；syscall 边界；`read_checked`/`write_checked`/`user_slice_addr`；32 位目标；重叠检测。
  - **测试**：新 `crates/lanc/tests/audit_cap.rs` **2 项**（3.38s）：`audit_ledger_counts_cap_user_address_and_copy_boundaries`（正向 5 函数逐行计数：`peek` Cap 构造 1、`copy_in`/`copy_out` 用户拷贝 1、`mk_slice`/`mk_ptr` 用户地址 1；汇总「共 5 个函数含 unsafe / 能力构造 / 用户地址边界」「0 个缺」）；`audit_requires_reason_for_user_copy_and_allows_safe_user_addr`（`bad_copy` 缺理由 → exit 1 + `E-UNSAFE-REASON` + 「用户拷贝边界」+ 账本 `[缺理由]`；`mk_ptr` 纯安全构造 → exit 0 + `用户地址 1 [OK]`；空程序 → exit 0 + 提示）；`--bin lanc` **63/63**（含 audit 单测 3）；`checks` 旧 `audit_*` 3 项全过；回归 `checks` 364、`nll` 2、`nll_driver` 3、`borrow_soundness` 42、`move_borrow` 2、`enum_drop` 2、`box_heap` 5、`user_ptr` 3、`user_copy` 2、`user_range` 2、`test_cmd` 22（含修复 AI 297 A2）等全过；tests 1461→**1464**（+`audit_cap` 2、+audit 单测 1；+297 `test_cmd` 1 = **1465**）；precheck 334.1s（树 `5d02d93`+R32）：`l-frontend` 66、`l-types` 50、`l-hir`+`l-borrow` 143、`--bin lanc` 63、`clippy` 首轮 doc 列表缩进 → 修注释后 0；`checks` 364 + `nll` 2 + `nll_driver` 3 + `borrow_soundness` 42 + `move_borrow` 2 + `enum_drop` 2 + `audit_cap` 2 + `box_heap` 5 + `user_ptr` 3 + `user_copy` 2 + `user_range` 2 + `test_cmd` 22 + 18 系 57 = 506/1 ignored → **830 passed / 1 ignored**（61 行）；官方门稳定树重跑 **exit 0 / 1467 passed / 0 failed / 6 ignored / 120 行 / 539.7s / `QUALITY GATE PASSED` / 门后孤儿 0**（`2202efa`+R32；首轮门 21:14 启动后 297 收尾/298 Cargo 落盘致 1465 不含 298 两测试 → 作废；touch 298 文件后重跑；门期间无其他提交、代码/测试树一致；1467 = 1461 + audit_cap 2 + audit 单测 1 + 297 test_cmd 1 + 298 dap 2）；提交 `fb3ca46`（+状态提交）；R32 CI 推送后触发（pending）。
  - **GAP-03 / GL-09 现状（R31 后）**：🟡（R31 后 owned enum 的 needs_drop/drop glue/move/borrow/match 绑定/`#[no_alloc]` 与 struct/Vec/Box 对齐；纯数据 enum 复制不变；R30 移动即写自动覆盖 enum 移动点）；**仍缺** 多 owned 字段部分绑定泄漏细化、`*r` 通过引用移动、闭包捕获 owned、`Box` 字段部分移动、R14–R18 既有项、OQ-U-07/08/09、线程/锁/SMP/litmus（内存模型侧 GL-04c）。
  - **GAP-02 / 借用健全性现状（R30 后）**：GAP-02 已关闭（R138 42 例）+ R30 移动点补漏（5 个绕过关闭；`tests/move_borrow.rs` 2 项）。
  - **GAP-07 / GL-04d 现状（R32 后）**：🟡（R27 类型层 + R28 拷贝边界 + R29 范围算术/fail-closed + **R32 审计账本/OQ-U-10 设计稿**；`UserPtr`/`UserSlice`、`user_copy_in/out`（`min` 夹取 + 纯数据 + `unsafe` + 范围 fail-closed）、`user_ptr_in_range`/`user_slice_in_range`）；**仍缺** 见上。
  - **GL-11c / GAP-30 现状（R26 后）**：🟡（`Box` 可装 owned 类型；`box_new`/`Box::new`/`box_take`；`*b` 读写；`&*b`/`&mut *b`；`b.field`（Copy 字段）；元素 drop glue + 外壳 free；struct 字段/数组/参数/返回；`#[no_alloc]`/ISR 计分配）；**仍缺** `box_set`/非 Copy `*b=`、`Box<dyn Trait>`、模式解构、`HashMap`、完整 std、async/事件循环、TLS/threads、core/alloc/std crate。
  - **GL-11b/GAP-29 现状（R24 后）**：🟡 主体可用（NLL 第一刀 + 驱动风格回归/引用绑定重赋值）；仍缺返回借用传播、Index·Deref 精确路径、真实内核/硬件跑测、GL-11d。
  - **GL-11a/GAP-28 现状（R22 后未变）**：const 读取/运算/浮点/`as`/静态聚合/枚举/数组长度/断言/布局内建/寄存器布局/内建泛型长度；`const fn` 最小+循环/赋值+有界递归+数组下标读/数组 for-each+结构体字段读+`match` 表达式；**仍缺**位域（OQ-U-05）、const 泛型（OQ-U-06，依赖 GL-04b）、`const fn` 长度位置、字符串/非零指针静态初值、枚举 `==`、`const fn` `unsafe`。
  - **P0 项现状**：GAP-03 🟡（R31）；GAP-07 🟡（R32）；GAP-25 🟡（R21 后未变，conformance 100 正/111 负、差分/可复现/QEMU 目标机/回归归档）；**P0 均未关闭**。
  - 门/孤儿：**官方门稳定树重跑 exit 0 / 1467 passed / 0 failed / 6 ignored / 120 行 / 539.7s / `QUALITY GATE PASSED` / 门后孤儿 0**；提交：**`fb3ca46`**（8 文件 +425/−90；+状态提交）；CI 推送后触发（pending；恢复后回填）。**暂停中：用户 21:32“本轮结束后先暂停”，R33 不自动开始。****Gate-L 未过、无发布**；P0 = GAP-03/07/25。
- **修复支线（均已提交，main）**：273–297 已提交（…291 `5515ee9`+回填 `78b59cd`；292 `7acaf0e`+回填 `04df285`；293 `67d21a2`+回填 `0ea1275`；294 `07b65c2` 设计稿 + 批准 `4a9018e`（A1 已由 296 实现；A2 已由 297 实现）；295 `2586e1c`+回填 `94c35a6`；296 `b99b585`+296b `44925c3`+收尾 `4de596c`；297 `5d02d93` A2 `assert_eq` 标量元素（`l-borrow/check.rs`、`move_check.rs`、`l-codegen-llvm/emit.rs`、`l-hir/check.rs`、`l-mir/{dce,lower,mir,print,verify}.rs`、`lanc/src/test_runner.rs`、`test_cmd.rs` 21→22；新增 `Rvalue::AssertSeq` + host `@__man_assert_seq`）；Lead 独立复核 `742752d`）；298 WIP 观察中，不碰。Lead 另有 ED-54..ED-60 等文档提交。
- **待修清单**：277 条已由 281 核对删除；287–297 回填；R32 无新增待修项；新路径 `规划清单/Man语言-待修清单.md`。
- **当前工作树**：主线 R32 已提交（`fb3ca46` + 状态提交）；修复 AI 299 WIP 与 Lead 文档 WIP 观察中，不碰。
- **边界**：**Gate-L 未过、无发布**；剩余 P0 = GAP-03/07/25；GAP-28/29/30/07 🟡 部分；诊断码 **100**。

## 二、下一步

- **主线 AI（暂停中，用户 21:32“本轮结束后先暂停”；恢复后自动开始）**：**R33/40**——**GAP-25**（conformance 错编译/H2 stdout 差分/CI 证据/回归归档扩量）；或 **GAP-07 第五刀**（`user_validate`/EFAULT 返回协议；或等 OQ-U-10 裁决后 `cap_derive` 最小静态部分）；或 **GL-11c 剩余**（HashMap 评估/第一刀、async/事件循环、TLS/threads）；或 **GAP-03 细化**（多 owned 字段部分绑定）；或 GL-11a 剩余；之后 P0 GAP-03/07/25 → GL-11c → GL-11d/GL-11f–k → GL-08/09/10/手册/契约；按台账推进。
- **修复 AI**：续期窗口 30 轮继续待修清单；只修支线，不碰主线 core；297 已提交（`5d02d93`）；294 A1+A2 均已实现。
- **Lead/用户**：合并/统一门以 GitHub 为准；对外只写“开发中 / Gate-L 未过 / 未发布”；**OQ-U-10（Cap 撤销/派生/epoch）待裁决**。
- **注意**：同一时间只一个全量门；发现修复 AI/Lead WIP 编译/测试不过时不要跑全量门；跑前看进程；改 `.ps1` 后保留 BOM（P-15）；**修复 AI 若在 precheck 期间提交 Cargo 改动（P-48：cargo 按 mtime 假 fresh→旧 exe），须 touch 其改过的文件或 `cargo clean -p` 后复跑 precheck/门**；precheck 清单要含 `checks`/`nll`/`nll_driver`/`borrow_soundness`/`move_borrow`/`enum_drop`/`audit_cap`/`box_heap`/`user_ptr`/`user_copy`/`user_range`/`test_cmd`/`l-types`/`--bin lanc`；`dap` 由门覆盖（并发时可能抖动，单独复跑确认）。

## 三、本轮（主线 R32）新增/改动文件

- 代码：`crates/lanc/src/audit.rs`（`user_sites`/`user_copy_sites`/`Counts`/计数/`ok()`/`audit_program`/单测 3）；`crates/lanc/src/main.rs`（`run_audit` 输出与消息）。
- 测试：新 `crates/lanc/tests/audit_cap.rs`（2 项）。
- 文档：`docs/l9.5/gap-07-audit-boundary-2026-12-19.md`（新）、19 §4.12 OQ-U-10、22 GAP-07（行重写）、17 GL-04d（三处）、10 章状态、三环 GL-04d、`docs/l3/kernel-unsafe-policy.md` §4、14 章 CLI 表（2 行）、21 §282、`KNOWN_PITFALLS` P-49；台账、`HANDOFF.md`、`status/manifest.json`、交接。
