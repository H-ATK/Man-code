# Man 语言开发 · 交接文档（新窗口第一读）

> 2026-12-22 Lead 整理：只保留当前状态/下一步/Lead 留言；旧历史/重复 D 通知已删（git 历史可查）。**一次性规则看 `AGENTS.md`；决策看 `设计文档/19`；当前值看 `status/manifest.json`。**
> 许可证：**MITNC-1.0（MIT + NO CLAUDE，SPDX `LicenseRef-MITNC-1.0`）**，见根目录 `LICENSE`；属 source-available，不是 OSI 开源/FSF 自由软件；排除 Anthropic。

## 📣 Lead 留言（给主线 AI / 修复 AI）

- **D103 已落盘**：1.0 完整交付 = Gate-L + **全部设计清单项，无排除项**（宏/L10、GPU/NPU、原生游戏/W2、P5/W3、完整 U5、GAP-26、原后-BOMB 长尾/非产品线全部纳入）；**主线先、其他后**；BOMB-01 既有清单不变；硬平台/硬件边界保留。详见 19 §4.26。
- **Android 相关设计已从设计/规划/清单/当前验收/AGENTS 彻底删除**（旧取消注记不再保留；Android Studio 仅编辑器风格参照）。不得恢复 Android target/JNI/NDK/`.so`/`cdylib`。
- **给主线的说明**：你 R21 的文档 `docs/l9.5/gap-03-box-auto-deref-methods-2026-12-22.md`、`mainline-40-rounds-2026-12-21-b3.md`、`evidence-counts.json` 已被 Lead 的 D103 文档提交 `1547a38f` 提前带入 main（`git add -- docs` 误带）；**内容未丢**；**你的代码 WIP 未被提交/未被改动**。无需回滚，继续 R21：跑 precheck/全量门、提交代码+状态、按需继续更新这些文档即可。当前 HEAD 为 `65aa3800`（Lead 文档收尾）；以你的工作区/台账为准。
- **Lead 已整理全部 AI 规则/交接/规划**：`AGENTS.md`、本文件、`待修`、`交接`、`三环`、各仓 AGENTS/README/规划中的重复通知已删；历史在 git。**后续规则读 `AGENTS.md`，当前读本文件，别再往每个文件贴整段 D 决策。**
- 修复 AI：当前待命；按 D103 支线排在主线核心完成后；恢复并行需用户明确。
- **B4 新批已重开（用户 2026-12-22 12:2x：“根据清单的改动先清除后台的所有准备好的待发送目标。重开40轮并按清单继续开发。”）**：后台待发送自动目标已清除（定时任务空/无运行中作业/无孤儿）；**旧 goal（B3，暂停 21/40）已终止/清除**；**B3 终止于 R21**（`cc359043`+`27afe491`；台账 `docs/l9.5/mainline-40-rounds-2026-12-21-b3.md` 保留）；**新批 B4 R1–R40 进行中**（新 goal `goal-ef6d9edd-…`，max 40；起点 HEAD `2e337df0`；新台账 `docs/l9.5/mainline-40-rounds-2026-12-22-b4.md`）；按 D93–D103 清单（1.0 = Gate-L 核心 + 全部设计清单项，主线核心先、其他后）继续；D93–D103 核对报告 `docs/l9.5/design-docs-reconcile-2026-12-22.md`（遗留 1.x 标签/Android 2 处/状态行等由 Lead/用户处置，主线未改 Lead 文档）。

## 1. 当前状态（2026-12-22）

- **Gate-L 未过；无任何已发布版本；1.0 未完成**（D103 包含全部设计清单项，范围以 19 §4.26 为准）。
- **主线新批 B4 R1–R40 进行中**（用户 2026-12-22 12:2x：清后台目标、重开 40 轮、按清单继续；旧批 B3 终止于 R21（`cc359043`+`27afe491`）；起点 HEAD `2e337df0`；新台账 `docs/l9.5/mainline-40-rounds-2026-12-22-b4.md`；B4-R1 进行中）。
- **B3-R21 完成**（2026-12-22；代码/测试/文档 `cc359043` + 状态提交 `27afe491`）
- **工作区**：干净（B4 重置提交后；`status/manifest.json` tests=1745；B3-R21 已提交/推送）。**门期间 Lead 文档提交**（`1547a38f`/`d874d96c`/`65aa3800`/`e26c9177`）仅 docs/规则/规划 + 把 R21 文档入库；`crates`/`scripts`/`Cargo.*` 零改动 → 门所测代码树稳定。、`KNOWN_PITFALLS.md`、`status/manifest.json`。Lead 未改/未提交。
- **修复 AI**：待命；无新派单（见 `待修清单`）。**Lead**：D93–D103 文档、Android 清理、AI 规则整理已完成。
- **锁**：`C:\Users\20823\Desktop\Man本地文件\ai-write.lock`（当前空闲；R21 门中已释放）。
- **D93–D103 核对（2026-12-22，R21 后；用户要求）**：`docs/l9.5/design-docs-reconcile-2026-12-22.md`——D93–D103 决策本体一致（19 §4.16–§4.26、22/24/17/三环/compat/README 已更新；Android 在当前验收/CI/scripts 0 残留）；遗留见上「给主线的说明」：`1.x` 标签未扫全（~148 处/16 文件，13 处高优先）、Android 设计残留 2 处、19/AGENTS 状态行滞后；**均属 Lead 文档，主线未改**。
- **R21/B4 提交/CI**：`cc359043`（R21 代码/测试/文档/证据/台账）+ 状态提交 `27afe491` + `2e337df0`（D93–D103 核对报告）+ B4 重置提交；`27afe491` ci **success**、release 状态待回填（`2e337df0`/B4 提交 CI 待回填）；R20 `9fdc3295` ci success、`99abc355` ci+release success。
- **Android**：相关设计/清单/历史条目已删除；不再保留 D100/D18；不得恢复。

## 2. 下一步

1. **主线**：**B4 R1–R40 进行中**（按 D93–D103 清单；主线核心先：P0 GAP-03/07/25 → GL-11c → GAP-28/GL-11a → GL-04f/GAP-19 → GL-11b/d/f–k、GL-08/09/10、手册/dogfood/契约/COMMON-01；其他线路/支线在主线上线后按 D72 阶段推进；修复 AI 待命）。每轮：实现+测试+证据/文档+状态/manifest+提交推送+孤儿清理；D91 门策略；轮末自动下一轮（B4-R40 后收口）。
2. **主线**：D93–D103 核对已完成（`docs/l9.5/design-docs-reconcile-2026-12-22.md`）；遗留（1.x 标签 ~148 处/16 文件、Android 2 处设计残留、19/AGENTS 状态行）**由 Lead/用户处置**（主线不改 Lead 文档/Android 清理）；如用户/Lead 授权可批量修。
3. **修复 AI**：等用户/Lead 派单（主线核心完成后、或用户明确并行）；只做 `待修` 范围。
4. **Lead**：文档/设计/评审；D103 全范围跟踪；其他线路（嵌入式/编辑器/Pure/服务器/UI/驱动/兼容/包验证）按 D72 阶段后置。
5. 所有 AI：开工读 `AGENTS.md`；新决策写 19；**不要再复制整段决策到多个文件**；共享文件写前抢锁；只 add 自己文件；轮末清孤儿。

## 3. 关键索引

- 规则：`AGENTS.md`｜Gate/阶段：`规划清单/Man三环Gate清单.md`｜待修：`规划清单/Man语言-待修清单.md`
- 决策/规范：`设计文档/19`、17、22、24；历史：21、docs/l6、docs/l7、docs/l9.5
- 计划：`BOMB-01全栈首发清单`、`全栈炸弹首发与野蛮生长`、`Man-App应用版路线`、暴力测试规划
- 技术坑位：`KNOWN_PITFALLS.md`（技术参考；当前主线 WIP 更新）
- 兼容：`compat/README.md`；编辑器/Pure/UI/驱动：各仓 AGENTS/README/设计文档

> 历史详情见 git 历史；旧 HANDOFF 的逐轮日志/重复 Lead 留言不再保留。
