# 待修专项证据索引（修复 AI · 新窗口 423–462，2026-12-20）

> 本文件是**新窗口 423–462** 的逐轮导航索引（修复 AI）；上一窗口 383–422 索引见 `docs/l6/repair-index-383-422.md`。
> 权威状态以 `规划清单/Man语言-待修清单.md`（精简版：「当前窗口与状态」块每轮原地更新）与 `docs/l7/acceptance-18.8.md` §0.4 为准。
> 用户 2026-12-20 指示：**每修完一条并验证 → 立即从待修清单彻底删除**；「继续。每轮结束后自动开启下一轮。直接开40轮。如果都修完了就先在后台等着。等主线往前推。有新的内容需要修时就直接动手开始修。」→ 本窗口 40 轮（项目 423–462；额度 280→320）。
> 本索引只记「本轮做了什么 + 证据」，不复制正文。

## 逐轮索引

| 轮 | 证据文件 | 内容 |
|---|---|---|
| 423 | [`repair-423-dap-output-forwarding-2026-12-20.md`](repair-423-dap-output-forwarding-2026-12-20.md) | **DAP 调试目标 stdout/stderr 转发 `output` 事件**：旧 `Stdio::null()` 丢弃程序 print → 重定向到 `%TEMP%\lanc-dap-<pid>.{stdout,stderr}.log`，停点/退出前按行增量发 `output`（category=stdout/stderr；非实时流式）；403 清扫扩展到死 PID 日志 + 测试 `Dap::drop` 清理；`dap` 103→105（`773de63`+`f89e8a9`） |
| 424 | [`repair-424-dap-stepin-pause-race-2026-12-20.md`](repair-424-dap-stepin-pause-race-2026-12-20.md) | **`stepIn` 进长调用期间 `pause` 竞态（真 bug）**：迟到的 `DebugBreak` 断点事件被旧代码当新 pause → `continue` 在 callee `fn` 行假停 `reason=pause`（3/3 复现）；修：`pause_pending`/`stale_pause` 计数——非 pause 停点把未到事件记过时、`wait_loop` 收到即吞掉；新端到端 1 项；`dap` 105→106（`604a97b`） |
| 425 | [`repair-425-cross-command-temp-sweep-2026-12-20.md`](repair-425-cross-command-temp-sweep-2026-12-20.md) | **跨命令统一清扫 `%TEMP%` 残留**：旧各命令只清自己的模式 → 某命令长期不再运行时残留永留；新增 `sweep_stale_temp_dirs` 在任一真实子命令启动时清所有已知模式（只删死 PID；`lanc-<pid>` 仍 >15min；含 423 dap 日志）；`checks` 382→383（`ba8068c`） |
| 426 | [`repair-426-stepout-return-addr-user-bp-2026-12-20.md`](repair-426-stepout-return-addr-user-bp-2026-12-20.md) | **`stepOut` 返回地址已有用户断点守护 + callee→caller 返回地址场景**：R347 实为 main 级（`stepOut` 目标=离开 main、无临时断点）→ 两处 StepOut 补 `!breakpoints.contains_key(&ret)`（与 next/entry 一致、防御性）；新端到端覆盖 callee stepIn→stepOut→next-line 断点→exit 3；旧代码亦通过（无行为差异，如实）；`dap` 106→107（`b1ae4b0`） |
| 427 | [`repair-427-patrol-r11-wip-2026-12-20.md`](repair-427-patrol-r11-wip-2026-12-20.md) | **待命/巡检（无新代码）**：§3.2 可独立项耗尽；主线未新增待修；BOM（mans.toml/lock/target.toml）、`lanc test` 选项边界、`edit --script` CRLF、`new` 名字边界、tar 路径穿越校验探针均无缺陷；R11 WIP（门在跑）；release 中间态（`604a97b` in_progress、`b1ae4b0` pending） |
| 428 | [`repair-428-edit-crlf-end-insert-2026-12-20.md`](repair-428-edit-crlf-end-insert-2026-12-20.md) | **`lanc edit` CRLF 写坏行尾（发现型真 bug）**：`ab\r\n` + `End` + `x` → 旧字节 `ab\rx\n`（CR 跑到行中间、文本错位）；修：`from_text` 剥行尾 `\r`、`crlf` 标志按原风格保存、混合归 LF；单元 2 + 端到端 1；`bin` 64→66、`cli` 61→62（`ec60c7d`） |
| 429 | [`repair-429-edit-bom-home-insert-2026-12-20.md`](repair-429-edit-bom-home-insert-2026-12-20.md) | **`lanc edit` BOM 被行首插入挤到中间（发现型真 bug）**：BOM 文件 `Home`+插入 → 旧 `20 EF BB BF...`（BOM 进中段）→ `--check` 报 `E-LEX-CHAR`；修：`Buffer.bom` 单独保存、`text()` 放回文件头（与 428 CRLF 兼容）；单元 1 + 端到端 1；`bin` 66→67、`cli` 62→63（`ae2649b`） |
| 430 | [`repair-430-edit-script-bom-2026-12-20.md`](repair-430-edit-script-bom-2026-12-20.md) | **`lanc edit --script` 脚本 BOM 污染首行命令（发现型真 bug）**：BOM 脚本 → 旧 `E-EDIT-SCRIPT: 第 1 行：不认识的命令 BOM+i`、exit 1；修：`run_script` 先剥开头 BOM；单元 1 + 端到端 1；`bin` 67→68、`cli` 63→64（`c998360`） |
| 431 | [`repair-431-dap-stepin-pause-flaky-hardening-2026-12-20.md`](repair-431-dap-stepin-pause-flaky-hardening-2026-12-20.md) | **主线登记：DAP stepIn+pause 门满载偶发（修复 AI 424/426 竞态收口）**：测试断言过严（合法竞态：pause 停在调用行 13；补回 0xCC 再停一次调用行断点）→ 硬化：首停接受调用行 pause；continue 循环允许调用行 breakpoint 中间停、**任何再停 reason=pause 仍判失败**；4 次内须到 after 行断点、退出码 0；旧 424 前代码 F2P 保留；10 并行×2=20/20；全量 dap 107；删该待修条目（无新测试） |
| 432 | [`repair-432-patrol-r11-gate-retry-2026-12-20.md`](repair-432-patrol-r11-gate-retry-2026-12-20.md) | **待命/巡检（无新代码）**：主线未新增待修；探针 fmt `--check` BOM / fmt BOM / doc BOM 均正常；R11 WIP 门重试中（cargo×2+qemu）；release 中间态（`c998360` in_progress、`44b338f` pending；dev-latest win-full 短暂缺失-上传中） |
| 433 | [`repair-433-r11-closeout-reconcile-2026-12-20.md`](repair-433-r11-closeout-reconcile-2026-12-20.md) | **R11 收口核对（无新代码）**：R11 `7c4921b`+`73a93da`+`6f29d15`；门尝试 5 **1631/0/6/132 行/811.2s/门后孤儿 0**（conformance 15）；**431 的 424 测试硬化经 R11 门满载验证通过**；门尝试 3 的 `no_alloc_rejects_indirect_calls` 怪诊断未复现（30/30；`no_alloc_violations` 定义序确定）→ 观察项；无新增待修；当前 1631 |
| 434 | [`repair-434-439-d91-standby-r12-closeout-2026-12-20.md`](repair-434-439-d91-standby-r12-closeout-2026-12-20.md) | **D91 门中只读待命（无代码/未提交）**：主线新规 D91（门中修复 AI 只读/不跑 Cargo/不提交/不改共享文件）；R12 WIP 开工 + cargo×2 precheck；R11 发布 `44b338f` success→dev-latest 一致 |
| 435 | [`repair-434-439-d91-standby-r12-closeout-2026-12-20.md`](repair-434-439-d91-standby-r12-closeout-2026-12-20.md) | **D91 门中只读待命**：`LOCK: mainline R12 门中 15:10:44`；apply 检测到 cargo 运行后主动跳过提交（`GATE-RUNNING -> skip`）；仅留证据草稿 |
| 436 | [`repair-434-439-d91-standby-r12-closeout-2026-12-20.md`](repair-434-439-d91-standby-r12-closeout-2026-12-20.md) | **D91 门中只读待命**：R12 收口 docs WIP 已备（KNOWN_PITFALLS/mainline-40-rounds/三环/待修/设计文档 10/17/21/22 + 新 gap-03-array-element-init + array_init.rs）；cargo×2 + qemu；未触碰 |
| 437 | [`repair-434-439-d91-standby-r12-closeout-2026-12-20.md`](repair-434-439-d91-standby-r12-closeout-2026-12-20.md) | **D91 门中只读待命**：R12 属借用/codegen 类 → 全量门+完整 conformance 耗时长（~13min+）；R11 发布 `73a93da` in_progress（linux 已更新 07:13:23）；未触碰 |
| 438 | [`repair-434-439-d91-standby-r12-closeout-2026-12-20.md`](repair-434-439-d91-standby-r12-closeout-2026-12-20.md) | **D91 门中只读待命**：**R11 发布终态确认**（`73a93da` success 07:18:27 → dev-latest 一致 `73a93da` 07:18:21）；R12 门仍跑（cargo×2 ~16min） |
| 439 | [`repair-434-439-d91-standby-r12-closeout-2026-12-20.md`](repair-434-439-d91-standby-r12-closeout-2026-12-20.md) | **R12 收口核对 + 非门窗口补记**：R12 `ecb0805`+`c3bc048`（GAP-03 第九刀/GL-04a 数组元素级部分初始化 + 元素级 move/drop；修旧双 free P0；`array_init` 2；诊断码 102）；precheck 1 359s/930；**门尝试 1 1633/0/6/133 行/749.4s/门后孤儿 0**；最终 1633；**D91 实测 1 次过无 flake**；R1–R12 完成；R11 发布终态 `73a93da`；无新增待修 |
| 440 | [`repair-440-443-d91-standby-r13-closeout-2026-12-20.md`](repair-440-443-d91-standby-r13-closeout-2026-12-20.md) | **非门窗口只读探针 + R13 门中**：`env --json`/`--diag-format json` 合法 JSON、`doc --format json` exit 2（不支持）；R13 开工（GAP-07 第七刀 `user_slice_addr`+copy 重叠+32 位上限）+ `LOCK: mainline R13 门中 15:35:42`；未触碰 |
| 441 | [`repair-440-443-d91-standby-r13-closeout-2026-12-20.md`](repair-440-443-d91-standby-r13-closeout-2026-12-20.md) | **D91 门中只读待命**：R13 门中（P0/借用/codegen 全量门+完整 conformance；cargo×2+qemu；~15min）；R13 证据 `gap-07-user-slice-addr-overlap-32bit` + `user_overlap_addr.rs`；R12 发布 `c3bc048` in_progress；未触碰 |
| 442 | [`repair-440-443-d91-standby-r13-closeout-2026-12-20.md`](repair-440-443-d91-standby-r13-closeout-2026-12-20.md) | **D91 门中只读待命 + R12 发布终态确认**：`c3bc048`（R12 收口）**success**（07:43:14）→ dev-latest 一致于 `c3bc048`（07:43:07）；R13 门仍跑（~18min）；R13 收口 WIP 出现（KNOWN_PITFALLS/mainline-40-rounds/三环） |
| 443 | [`repair-440-443-d91-standby-r13-closeout-2026-12-20.md`](repair-440-443-d91-standby-r13-closeout-2026-12-20.md) | **R13 收口核对 + 非门窗口补记**：R13 `ebe71b7`+`0ef5329`（GAP-07 第七刀/GL-04d：`user_slice_addr` + `user_copy_in/out` 重叠检测 + 32 位 2^31/64 位 2^47 USER 上限；`user_overlap_addr` 2；诊断码 102；BI-09 函数名）；precheck 1 342s/932；**门尝试 1 1635/0/6/134 行/714.4s/门后孤儿 0**；最终 1635；D91 连续两轮 1 次过；R1–R13 完成；无新增待修 |
| 444 | [`repair-444-448-d91-standby-r14-closeout-2026-12-20.md`](repair-444-448-d91-standby-r14-closeout-2026-12-20.md) | **非门窗口待命**：R14 开工（`l-borrow/*`、`l-codegen-llvm/emit.rs`、`l-hir/*`、`l-mir/*`、`lanc/src/audit.rs`）；R13 发布 `0ef5329` in_progress；未触碰 |
| 445 | [`repair-444-448-d91-standby-r14-closeout-2026-12-20.md`](repair-444-448-d91-standby-r14-closeout-2026-12-20.md) | **D91 门中只读待命**：`LOCK: mainline R14 门中 16:00:29` + cargo×2；R14 收口 WIP（KNOWN_PITFALLS/mainline-40-rounds/三环/待修）；R13 发布中间态（linux 08:02:04；SHA256SUMS/win 仍 c3bc048）；未触碰 |
| 446 | [`repair-444-448-d91-standby-r14-closeout-2026-12-20.md`](repair-444-448-d91-standby-r14-2026-12-20.md) | **D91 门中只读待命**：R14 门中（cargo×2+qemu；~14min）；R13 发布 `0ef5329` in_progress（linux 已更新 08:02:04）；未触碰 |
| 447 | [`repair-444-448-d91-standby-r14-closeout-2026-12-20.md`](repair-444-448-d91-standby-r14-closeout-2026-12-20.md) | **D91 门中只读待命 + R13 发布终态确认**：`0ef5329`（R13 收口）**success**（08:07:06）→ dev-latest 一致 `0ef5329`（08:07:00）；R14 门仍跑（~19.5min，qemu 曾消失再现=可能重试） |
| 448 | [`repair-444-448-d91-standby-r14-closeout-2026-12-20.md`](repair-444-448-d91-standby-r14-closeout-2026-12-20.md) | **R14 收口核对 + 非门窗口补记**：R14 `4c80ce4`+`784c3c9`（GAP-07 第八刀/GL-04d：字节级严格批量 checked 读写 `user_read_bytes_checked`/`user_write_bytes_checked`；`user_bytes_checked` 2；诊断码 102；BI-09 +2 函数名）；precheck 1 377s/934；**门尝试 1 1637/0/6/135 行/809.3s/门后孤儿 0**；最终 1637；D91 连续三轮 1 次过；R1–R14 完成；无新增待修 |
| 449 | [`repair-449-453-d91-standby-r15-closeout-2026-12-20.md`](repair-449-453-d91-standby-r15-closeout-2026-12-20.md) | **非门窗口待命**：R15 开工（新 `crates/lanc/tests/user_addr_limit_32.rs`）；R14 发布 `784c3c9` in_progress；未触碰 |
| 450 | [`repair-449-453-d91-standby-r15-closeout-2026-12-20.md`](repair-449-453-d91-standby-r15-closeout-2026-12-20.md) | **非门窗口待命**：R15 WIP（`l-codegen-llvm/emit.rs` + `user_addr_limit_32.rs`）；R14 发布 `784c3c9` in_progress（dev-latest 仍 `0ef5329`）；未触碰 |
| 451 | [`repair-449-453-d91-standby-r15-closeout-2026-12-20.md`](repair-449-453-d91-standby-r15-closeout-2026-12-20.md) | **R14 发布终态确认 + R15 precheck 起只读待命**：`784c3c9` **success**（08:34:45）→ dev-latest 一致 `784c3c9`（08:34:38）；R15 WIP（emit.rs + user_addr_limit_32.rs）；cargo×2 起（precheck）；未触碰 |
| 452 | [`repair-449-453-d91-standby-r15-closeout-2026-12-20.md`](repair-449-453-d91-standby-r15-closeout-2026-12-20.md) | **D91 门中只读待命**：`LOCK: mainline R15 门中 16:35:22` + cargo/qemu；R15 证据 `gap-07-32bit-target-runtime-cap-link` 出现；收口 WIP（KNOWN_PITFALLS/mainline-40-rounds/三环/待修/设计文档）；未触碰 |
| 453 | [`repair-449-453-d91-standby-r15-closeout-2026-12-20.md`](repair-449-453-d91-standby-r15-closeout-2026-12-20.md) | **R15 收口核对 + 非门窗口补记**：R15 `6edaebf`+`a2b9877`（GAP-07 第九刀/GL-04d：riscv32 QEMU 运行期验证 2^31 + 修 cap helper 32 位链接 + **钉住 32 位切片胖指针缺陷（R16 修）**；`user_addr_limit_32` 3；诊断码 102；无新内建）；precheck 1 282s/937；**门尝试 1 1640/0/6/136 行/692.5s/门后孤儿 0**；最终 1640；D91 连续四轮 1 次过；R1–R15 完成；无新增待修；HANDOFF docs 索引 30→15 行 |
| 454 | [`repair-454-457-d91-standby-r16-closeout-2026-12-20.md`](repair-454-457-d91-standby-r16-closeout-2026-12-20.md) | **非门窗口待命**：R16 开工（`l-codegen-llvm/src/emit.rs`；qemu-riscv32 定向验证）；R15 发布 `a2b9877` in_progress；未触碰 |
| 455 | [`repair-454-457-d91-standby-r16-closeout-2026-12-20.md`](repair-454-457-d91-standby-r16-closeout-2026-12-20.md) | **D91 门中只读待命**：`LOCK: mainline R16 门中 16:57:10` + cargo×2/qemu；R16 证据 `gap-07-32bit-fat-pointer-slice-fix` 出现；WIP：emit.rs + user_addr_limit_32.rs（翻转 pin）+ 收口 docs；未触碰 |
| 456 | [`repair-454-457-d91-standby-r16-closeout-2026-12-20.md`](repair-454-457-d91-standby-r16-closeout-2026-12-20.md) | **D91 门中只读待命**：R16 门中（cargo×2+qemu，qemu 曾消失再现=可能重试；~14.5min）；R15 发布 `a2b9877` in_progress 偏久（~18min，dev-latest 仍 `784c3c9`） |
| 457 | [`repair-454-457-d91-standby-r16-closeout-2026-12-20.md`](repair-454-457-d91-standby-r16-closeout-2026-12-20.md) | **R16 收口核对 + 非门窗口补记**：**R15 发布终态确认**（`a2b9877` success 09:05:48 → dev-latest 一致 `a2b9877` 09:05:42）；R16 `cfd97c6`+`ad47ba0`（GAP-07 第十刀/GL-04d：32 位切片胖指针修复——Aggregate 16B 槽 + zext len；riscv32 QEMU 扩 UserSlice/字节级五档；R15 pin 翻转；诊断码 102；**测试数不变 1640**）；precheck 1 298s/937；**门尝试 1 1640/0/6/136 行/784.1s/门后孤儿 0**；最终 1640；D91 连续五轮 1 次过；R1–R16 完成；无新增待修 |
| 458 | [`repair-458-462-d91-standby-r17-wip-window-end-2026-12-20.md`](repair-458-462-d91-standby-r17-wip-window-end-2026-12-20.md) | **非门窗口待命**：R17 开工（`l-hir/check`、`l-mir/lower`；后加 `l-types/lib`）；R16 发布 `ad47ba0` in_progress；未触碰 |
| 459 | [`repair-458-462-d91-standby-r17-wip-window-end-2026-12-20.md`](repair-458-462-d91-standby-r17-wip-window-end-2026-12-20.md) | **非门窗口待命**：R17 WIP 扩到 `l-types/src/lib.rs`（32 位容器/聚合布局）；R16 发布中间态（linux 09:24:25；SHA256SUMS/win 仍 a2b9877）；未触碰 |
| 460 | [`repair-458-462-d91-standby-r17-wip-window-end-2026-12-20.md`](repair-458-462-d91-standby-r17-wip-window-end-2026-12-20.md) | **非门窗口待命**：R17 仍在编辑（未进 precheck）；R16 发布 `ad47ba0` in_progress（~11min，偏久）；未触碰 |
| 461 | [`repair-458-462-d91-standby-r17-wip-window-end-2026-12-20.md`](repair-458-462-d91-standby-r17-wip-window-end-2026-12-20.md) | **R16 发布终态确认 + 非门窗口待命**：`ad47ba0`（R16 收口）**success**（09:28:05）→ dev-latest 一致 `ad47ba0`（09:28:01）；R17 WIP 未动；未触碰 |
| 462 | [`repair-458-462-d91-standby-r17-wip-window-end-2026-12-20.md`](repair-458-462-d91-standby-r17-wip-window-end-2026-12-20.md) | **新窗口 423–462 收尾（项目 320/320、goal 40/40）**：R17 WIP 仍在编辑（未进 precheck）；无新增待修；窗口小结（修复落地 423–431；主线 R11–R16 收口 1631→1640；D91 连续五轮 1 次过；发布链到 R16 `ad47ba0`；Gate-L 未过/无发布）；索引加 458–462；acceptance §0.4 加 17:28 复核；待修 462=320/320 |















