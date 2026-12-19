# GAP-07 主线 R32（2026-12-19）：`lanc audit unsafe` 用户地址边界账本 + OQ-U-10 Cap 撤销/派生协议设计

> 用户 2026-12-19：“继续。每轮结束后自动下一轮。直接开40轮” → **主线 R32/40**（P0 GAP-07 第四刀）。R27–R31 落 `UserPtr`/`UserSlice` 类型层、`user_copy_in/out` 显式拷贝边界、范围算术/fail-closed、借用/析构移动补漏后，R32 补 **GAP-07 审计面 + 撤销/派生设计门**：
> 1. 把 R27–R29 新增的**用户地址边界**纳入 `lanc audit unsafe` 账本（安全构造 `user_ptr_from`/`user_slice_from` 记入；必须 `unsafe` 的 `user_copy_in/out` 与 `unsafe` 块/`unsafe fn`/Cap 构造同级要求 `#[unsafe(reason)]`）；
> 2. 登记 **OQ-U-10（Cap 撤销/派生/epoch 协议）** 设计稿（19 章 §4.12）：语义、派生链、epoch 失效、`E-CAP-REVOKED`、与在途 DMA/MMIO 解映射/任务重启的关系、验收与不做的边界；**不把未实现的撤销写成已实现**（GAP-07 仍 🟡）。

## 1. 问题（R32 前）

- `lanc audit unsafe`（第 157 轮）只统计 `unsafe` 块 / `unsafe fn` / `cap_from_mmio` 构造点。R27–R29 新增的用户地址边界不在账本里：`user_ptr_from`/`user_slice_from`（安全构造，外部地址进入类型系统）、`user_copy_in`/`user_copy_out`（必须 `unsafe` 的显式拷贝边界）——审计输出看不到任何用户地址/Copy 边界点，无法作为 GAP-07 的"边界账本"。
- Cap 撤销/派生只有零散约束（不可伪造/不可复制/移动追踪；`&Cap` 期间移动冲突），没有成文协议：派生树、epoch 世代、撤销后旧句柄如何失效、`E-CAP-REVOKED` 触发点、在途 DMA/MMIO 解映射/任务重启的处理、与页表/地址空间的关系。GAP-07 的"撤销/派生"一项因此无法评审或验收 → 登记 OQ-U-10。

## 2. R32 交付（如实边界）

### 2.1 `lanc audit unsafe` 账本扩展（`crates/lanc/src/audit.rs` + `main.rs`）

- `FunctionAudit` 增两列：**用户地址**（`user_sites`：`user_ptr_from` / `user_slice_from` 调用点）、**用户拷贝**（`user_copy_sites`：`user_copy_in` / `user_copy_out` 调用点）；遍历走纯 HIR（`Call` 的 `Callee::UserPtrFrom`/`UserSliceFrom`/`UserCopyIn`/`UserCopyOut`），嵌套/数组/`match`/`asm`/闭包/`format` 都走到底；计数统一收进 `Counts`（R32 为 `walk_*` 减参）。
- **通过规则**：`justified`（`#[unsafe(reason = "...")]`）或 `unsafe_blocks == 0 && !unsafe_fn && cap_sites == 0 && user_copy_sites == 0`。
  - `user_copy_in/out` 与 `unsafe` 块/`unsafe fn`/`cap_from_mmio` **同级**：所在函数缺理由 → 审计失败 `E-UNSAFE-REASON`（消息改为「有 unsafe 块 / unsafe fn / Cap 构造 / 用户拷贝边界没写理由」）；`user_copy_*` 本身由 checker 强制在 `unsafe` 块内（`E-UNSAFE-REQUIRED`，R28）。
  - `user_ptr_from`/`user_slice_from` 是**安全构造**（范围校验在 `user_ptr_in_range`/`user_slice_in_range` 与 copy fail-closed 里）——只记入账本、**不强制理由**（函数可无理由通过，但审计输出显示「用户地址 N」）。
- 输出行多两列（保持原有列）：
  ```text
  unsafe 审计：a.man
    peek                     unsafe 块  1  Cap 构造  1  用户地址  0  用户拷贝  0   [OK]
    copy_in                  unsafe 块  1  Cap 构造  0  用户地址  0  用户拷贝  1   [OK]
    mk_slice                 unsafe 块  0  Cap 构造  0  用户地址  1  用户拷贝  0   [OK]
  共 5 个函数含 unsafe / 能力构造 / 用户地址边界，0 个缺 `#[unsafe(reason = "...")]`
  ```
  `audit_program` 把含 `user_sites`/`user_copy_sites` 的函数也纳入；空账本提示改为「没有函数使用 unsafe / 构造能力 / 用户地址边界」；缺理由错误含「用户拷贝边界」。退出码规则不变（缺理由 1 / 全有理由或无边界 0）。
- **不做的**：审计仍只查"有没有理由"，不查理由质量（code review）；不检查 `user_ptr_in_range`/`user_slice_in_range` 是否被调用；不把 `user_copy_*` 的 `unsafe` 检查搬进 audit（checker 已强制）；`lanc audit` 仍只支持 `unsafe` 子命令；无新诊断码（100）/关键字/EBNF/样本。

### 2.2 OQ-U-10 登记（19 章 §4.12）：Cap 撤销/派生/epoch 协议设计稿

- 记录在设计稿里（**待用户/Lead 裁决**，不实现）：`cap_derive(&parent, rights) -> Cap<T>`（派生链/父子关系/最小权限）、`cap_revoke(cap)` / 按域/任务批量撤销、**epoch 世代**（派生时记录 epoch；撤销使旧 epoch 失效；访问前 epoch 检查 → `E-CAP-REVOKED`）、撤销后旧句柄/派生句柄/在途 DMA/映射的失效语义、MMIO 解映射与任务重启、与页表/CR3/独立地址空间（GL-04d 其余）的耦合、验收（静态负例 + runtime epoch 检查 + QEMU 证据）、以及"当前只有 move 语义的消费式使用（`cap_revoke` 消费 Cap）+ 借用期移动冲突，**不是**跨别名撤销"的如实边界。
- 为什么现在登记而不是硬做：跨别名撤销需要运行时 epoch/派生状态 + 编译器检查点（访问前校验）+ 与页表/任务重启协议；在未定协议前实现会造出"看似撤销、实际可绕过"的假安全（违反红线）。R32 只把设计门与审计账本补齐；GAP-07 仍 🟡。

## 3. 测试

- 新 `crates/lanc/tests/audit_cap.rs` **2 项**：
  - `audit_ledger_counts_cap_user_address_and_copy_boundaries`：正向程序（`peek`：1 unsafe 块 + Cap 构造 1；`copy_in`/`copy_out`：用户拷贝 1；`mk_slice`/`mk_ptr`：用户地址 1）→ audit exit 0；逐行核对 `Cap 构造  1`/`用户地址  1`/`用户拷贝  1`/`[OK]`；汇总「共 5 个函数含 unsafe / 能力构造 / 用户地址边界」「0 个缺」。
  - `audit_requires_reason_for_user_copy_and_allows_safe_user_addr`：`bad_copy`（`user_copy_in` 在 unsafe 块但函数无理由）→ exit 1、`E-UNSAFE-REASON` 且含「用户拷贝边界」、账本 `bad_copy` 行 `用户拷贝  1` + `[缺理由]`；`mk_ptr`（纯 `user_ptr_from`，无 unsafe）→ exit 0、`用户地址  1` + `[OK]`；空程序 → exit 0 + 「没有函数使用 unsafe / 构造能力 / 用户地址边界」。
- `crates/lanc/src/audit.rs` 单元测试 2 → **3**（新增 `counts_user_address_and_copy_boundaries`：`user_ptr_from`+`user_slice_from`=2、`user_copy_in`+嵌套 `user_copy_out`=2、unsafe 块 1）；`cargo test -p lanc --bin lanc` **63/63**。
- 回归：`checks`（含旧 `audit_*` 两测试）、`user_ptr` 3、`user_copy` 2、`user_range` 2、`move_borrow` 2、`enum_drop` 2、`borrow_soundness` 42、`nll` 2、`nll_driver` 3、`box_heap` 5、`test_cmd` 21 等全过（审计/用户地址相关不受影响）。
- 测试总数：1461 → **1464**（`audit_cap` +2、`lanc` bin 单元测试 +1；无其他变动）。
- **precheck**（2026-12-19 21:07–21:14，334.1s，树 `5d02d93`（修复 AI 297：A2 标量元素断言 + `Rvalue::AssertSeq`；已 touch 其 11 个改动文件防 P-48 假 fresh）+ R32）：`l-frontend` **66**、`l-types` **50**、`l-hir`+`l-borrow` **143**、`lanc --bin lanc` **63**（含 audit 单测 3）、`clippy` 首轮 **1 处 `clippy::doc_lazy_continuation`（`audit_cap.rs` 文档列表缩进）→ 改文档注释后 `cargo clippy -p lanc --all-targets -- -D warnings` 0**；`checks` 364 + `nll` 2 + `nll_driver` 3 + `borrow_soundness` 42 + `move_borrow` 2 + `enum_drop` 2 + `audit_cap` **2** + `box_heap` 5 + `user_ptr` 3 + `user_copy` 2 + `user_range` 2 + `test_cmd` 22 + 18 系 57 = **506 passed / 0 failed / 1 ignored**；合计 **830 passed / 1 ignored**（61 result 行）。修 doc 后 `audit_cap` 2/2（0.04s）。
- **官方本地全量门（稳定树重跑；2026-12-19 21:27–21:36；main `2202efa`（修复 AI 298 收尾：仅证据/待修）+ R32 改动；树含 297 `5d02d93`、298 `4705db6`（`dap.rs` + `tests/dap.rs`，dap 62→64）等）**：**exit 0 / 1467 passed / 0 failed / 6 ignored / 120 result 行 / 539.7s / `QUALITY GATE PASSED`**；fmt 0、clippy 0、Linux musl check 过；QEMU boot smoke 1 + H1 fuzz 1（2.00s）；**门期间无其他提交**（`git log 2202efa..HEAD` 门末为空）、代码/测试树与门树一致；**1467 = 1461（R31）+ `audit_cap` 2 + audit 单测 1 + 修复 AI 297 `test_cmd` 1 + 修复 AI 298 `dap` 2**；**门后孤儿 0**（候选进程仅 DSH 自身；未杀任何测试进程；探针目录 `man_r32_probe` 已清理）。
  - **并发/窗口如实记录**：首轮门（21:14:33 启动于 `5d02d93` + R32）期间 297 收尾 `0759155`（docs/待修）与 **298 `4705db6`（Cargo：`crates/lanc/src/dap.rs` + `crates/lanc/tests/dap.rs`，dap 62→64）+ 收尾 `2202efa`** 落盘；首轮门结果 `1465`（不含 298 两测试，dap 旧二进制）→ **按协议作废**：`touch dap.rs/tests/dap.rs`（P-48 防假 fresh）后在稳定树 `2202efa` 重跑第二轮 → 1467、全绿（上方）。首轮门本身 exit 0/1465/629.6s 仅作参考，**以第二轮为准**。
- **CI**：R11–R31、280–298 success（**R31 `3203e52` ci `50490777287` / release `50490777331` 均 success**；297 `5d02d93` ci `50491085341` / release `50491085313` success；`0759155` ci `50491913453` success；**298 `4705db6` ci `50492547176` success / release `50492547208` in_progress**；`2202efa` ci `50492656594` success）；**R32 推送后触发**（HEAD 为本轮状态提交；写稿时 pending；恢复后下一轮核对回填）。
- **提交/孤儿**：**门后孤儿 0**；提交 **`fb3ca46`**（feature/tests/evidence：8 文件 +425/−90；在 `2202efa` 之上）；状态提交（10/17/21/22/三环/交接/台账/HANDOFF/manifest + hash 回填）见 `git log`。
- **用户 2026-12-19 21:32 指示“本轮结束后先暂停”**：R32 为本轮最后一轮，**R33 不自动开始**（等用户恢复）；台账/HANDOFF/manifest/交接已记暂停；goal 置 paused。

## 4. GAP-07 / GL-04d 现状与下一步

- R32 后：GAP-07 的**审计账本**覆盖 Cap 构造 / unsafe 块·fn / 用户地址构造 / 用户拷贝边界；**撤销/派生**有 OQ-U-10 设计稿可评审；`UserPtr`/`UserSlice` 类型层 + 拷贝边界 + 范围算术/fail-closed 已落（R27–R29）。
- **仍缺（GAP-07 🟡，P0）**：Cap 撤销/派生/epoch/`E-CAP-REVOKED`（OQ-U-10 待裁决）；页表/CR3/独立地址空间/映射权限校验；`validate`/EFAULT 与故障处理；TOCTOU；在途 DMA；MMIO 解映射；跨包域检查/链接分节；syscall 边界自动转换；`read_checked`/`write_checked`/`user_slice_addr`；32 位目标；重叠检测。
- **R33 候选**：**GAP-25**（conformance 错编译/H2 stdout 差分/CI 证据/回归归档扩量）；或 **GAP-07 第五刀**（`user_validate`/EFAULT 返回协议或 `cap_derive` 最小静态部分——须等 OQ-U-10 裁决）；或 **GL-11c 剩余**（HashMap 评估/第一刀、async/事件循环、TLS/threads）；或 **GAP-03 细化**（多 owned 字段部分绑定）；或 GL-11a 剩余。
- **Gate-L 未过、无发布**；P0 = GAP-03/07/25；GAP-28/29/30 均 🟡。
- 文档：本文件、19 §4.12 OQ-U-10、22 GAP-07、17 GL-04d、10 章状态、三环 GL-04d/GL-09、`docs/l3/kernel-unsafe-policy.md`、14 章 CLI 表、21 §282、`KNOWN_PITFALLS` P-49、台账、HANDOFF、manifest、交接。
