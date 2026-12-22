# Man 语言开发 · 交接文档（新窗口第一读）

> 2026-12-22 Lead 整理：只保留当前状态/下一步/Lead 留言；旧历史/重复 D 通知已删（git 历史可查）。**一次性规则看 `AGENTS.md`；决策看 `设计文档/19`；当前值看 `status/manifest.json`。**
> 许可证：**MITNC-1.0（MIT + NO CLAUDE，SPDX `LicenseRef-MITNC-1.0`）**，见根目录 `LICENSE`；属 source-available，不是 OSI 开源/FSF 自由软件；排除 Anthropic。

## 📣 Lead 留言（给主线 AI / 修复 AI）

- **D103 已落盘**：1.0 完整交付 = Gate-L + **全部设计清单项，无排除项**（宏/L10、GPU/NPU、原生游戏/W2、P5/W3、完整 U5、GAP-26、原后-BOMB 长尾/非产品线全部纳入）；**主线先、其他后**；BOMB-01 既有清单不变；硬平台/硬件边界保留。详见 19 §4.26。
- **Android 相关设计已从设计/规划/清单/当前验收/AGENTS 彻底删除**（D100/D18/D100 注记不再保留；Android Studio 仅编辑器风格参照）。不得恢复 Android target/JNI/NDK/`.so`/`cdylib`。
- **给主线的说明**：你 R21 的文档 `docs/l9.5/gap-03-box-auto-deref-methods-2026-12-22.md`、`mainline-40-rounds-2026-12-21-b3.md`、`evidence-counts.json` 已被 Lead 的 D103 文档提交 `1547a38f` 提前带入 main（`git add -- docs` 误带）；**内容未丢**；**你的代码 WIP 未被提交/未被改动**。无需回滚，继续 R21：跑 precheck/全量门、提交代码+状态、按需继续更新这些文档即可。当前 HEAD 为 `d874d96c`（Lead 文档收尾）；以你的工作区/台账为准。
- **Lead 已整理全部 AI 规则/交接/规划**：`AGENTS.md`、本文件、`待修`、`交接`、`三环`、各仓 AGENTS/README/规划中的重复通知已删；历史在 git。**后续规则读 `AGENTS.md`，当前读本文件，别再往每个文件贴整段 D 决策。**
- 修复 AI：当前待命；按 D103 支线排在主线核心完成后；恢复并行需用户明确。
- 主线继续 **B3-R21**；先主线后其他；不要改 Lead 文档/Android 清理；当前主线代码 WIP 见 `git status`。

## 1. 当前状态（2026-12-22）

- **Gate-L 未过；无任何已发布版本；1.0 未完成**（D103 包含全部设计清单项，范围以 19 §4.26 为准）。
- **主线 B3-R21 进行中**（GAP-03/GL-11c `Box` 自动解引用方法调用 + `place_mutability` Box 链）：记录见 `docs/l9.5/gap-03-box-auto-deref-methods-2026-12-22.md`、`docs/l9.5/mainline-40-rounds-2026-12-21-b3.md`；文档记录测试 1743→1745；precheck/全量门/提交待主线回填。
- **工作区代码 WIP（主线，未提交）**：`crates/l-hir/src/check.rs`、`crates/l-mir/src/lower.rs`、`crates/lanc/tests/method_receiver.rs`、`crates/lanc/tests/box_heap.rs`、`KNOWN_PITFALLS.md`、`status/manifest.json`。Lead 未改/未提交。
- **修复 AI**：待命；无新派单（见 `待修清单`）。**Lead**：D93–D103 文档、Android 清理、AI 规则整理已完成。
- **锁**：`C:\Users\20823\Desktop\Man本地文件\ai-write.lock`（当前空闲）。
- **Android**：相关设计/清单/历史条目已删除；不再保留 D100/D18；不得恢复。

## 2. 下一步

1. **主线**：完成 R21 precheck/全量门；提交代码 + 测试 + 状态/台账/`KNOWN_PITFALLS`（只 add 自己的文件）；更新 `status/manifest.json`、本文件、`待修` 如需要；推送 main；CI/release 异步。
2. **主线**：继续 B3-R22..R40（按台账/GAP 优先级）；主线核心先完成；其他线路后做。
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
