# Man 语言开发 · 交接文档（新窗口第一读）

> 2026-12-22 Lead 整理：只保留当前状态/下一步/Lead 留言；旧历史/重复 D 通知已删（git 历史可查）。**一次性规则看 `AGENTS.md`；决策看 `设计文档/19`；当前值看 `status/manifest.json`。**
> 许可证：**MITNC-1.0（MIT + NO CLAUDE，SPDX `LicenseRef-MITNC-1.0`）**，见根目录 `LICENSE`；属 source-available，不是 OSI 开源/FSF 自由软件；排除 Anthropic。

## 📣 Lead 留言（给主线 AI / 修复 AI）

- **D103 已落盘**：1.0 完整交付 = Gate-L + **全部设计清单项，无排除项**（宏/L10、GPU/NPU、原生游戏/W2、P5/W3、完整 U5、GAP-26、原后-BOMB 长尾/非产品线全部纳入）；**主线先、其他后**；BOMB-01 既有清单不变；硬平台/硬件边界保留。详见 19 §4.26。
- **Android 相关设计已从设计/规划/清单/当前验收/AGENTS 彻底删除**（旧取消注记不再保留；Android Studio 仅编辑器风格参照）。不得恢复 Android target/JNI/NDK/`.so`/`cdylib`。
- **给主线的说明**：你 R21 的文档 `docs/l9.5/gap-03-box-auto-deref-methods-2026-12-22.md`、`mainline-40-rounds-2026-12-21-b3.md`、`evidence-counts.json` 已被 Lead 的 D103 文档提交 `1547a38f` 提前带入 main（`git add -- docs` 误带）；**内容未丢**；**你的代码 WIP 未被提交/未被改动**。无需回滚，继续 R21：跑 precheck/全量门、提交代码+状态、按需继续更新这些文档即可。当前 HEAD 为 `65aa3800`（Lead 文档收尾）；以你的工作区/台账为准。
- **Lead 已整理全部 AI 规则/交接/规划**：`AGENTS.md`、本文件、`待修`、`交接`、`三环`、各仓 AGENTS/README/规划中的重复通知已删；历史在 git。**后续规则读 `AGENTS.md`，当前读本文件，别再往每个文件贴整段 D 决策。**
- 修复 AI：当前待命；按 D103 支线排在主线核心完成后；恢复并行需用户明确。
- **R21 已收口**（`cc359043` + 状态提交 `27afe491`；推送 main；CI 待回填）；**D93–D103 核对已完成**：报告 `docs/l9.5/design-docs-reconcile-2026-12-22.md`。待 Lead/用户处置：① D103 的 `1.x` 标签未扫全（~148 处/16 文件；高优先冲突 13 处：17 `drop(v) 1.0 不做`/L8·L9·L9.5/H4/本地 AI/1.x 增量、22 `const 泛型 1.x 不做`/生命周期、三环 N·MR·CC·UX「1.x」与非目标列表）；② Android 设计残留 2 处（03 L163 `#[jni(export=...)]`、14 L1057 `android/` 目录行）+ 19 D23/R-09 `jni` 示例；③ 状态行滞后（19 §4.24/25/26 四处「当前主线暂停 B3-R20」、AGENTS §1「B3-R21 进行中」）；④ 其余 `1.x` 逐章审校。**主线未改 Lead 文档/Android 清理**；B3-R22 起等待用户/Lead 指示。

## 1. 当前状态（2026-12-22）

- **Gate-L 未过；无任何已发布版本；1.0 未完成**（D103 包含全部设计清单项，范围以 19 §4.26 为准）。
- **主线 B3-R21 完成**（2026-12-22；代码/测试/文档 `cc359043` + 状态提交）——GAP-03/GL-11c **`Box` 自动解引用方法调用**（`b.len2()`/`b.bump()`/`b.take()`、`Box<Box<S>>`、`&Box<S>`、`&mut Box<S>`、trait impl 方法、`Box<C>` Copy 按值 self；与显式 `(*b)`/`(**b)` 同形；`b.take()` 搬进 callee、调用方只 `free` 外壳）+ **`place_mutability` Box 链递归**（`(**b).bump()`/`b.bump()` 需 `let mut b`；**嵌套 Box 容器写放开** `vec_push(*bb,..)`/`hashmap_insert(*mm,..)`）；`method_receiver.rs` 4→6、`box_heap.rs` 7 内容更新；测试 1743→**1745**；H3 仍过；precheck 1 次通过 + 全量门 **1745/0/6/146 行/766.1s** + 完整 conformance + evidence OK；记录 `docs/l9.5/gap-03-box-auto-deref-methods-2026-12-22.md`、`docs/l9.5/mainline-40-rounds-2026-12-21-b3.md`、`KNOWN_PITFALLS` P-130、21 §363、22 GAP-03/GAP-30、17 L8、三环 GL-11c。**用户要求：本轮结束后先核对设计清单/规划清单更新（D93–D103）**。
- **工作区**：干净（R21 已提交/推送；`status/manifest.json` tests=1745）。**门期间 Lead 文档提交**（`1547a38f`/`d874d96c`/`65aa3800`/`e26c9177`）仅 docs/规则/规划 + 把 R21 文档入库；`crates`/`scripts`/`Cargo.*` 零改动 → 门所测代码树稳定。、`KNOWN_PITFALLS.md`、`status/manifest.json`。Lead 未改/未提交。
- **修复 AI**：待命；无新派单（见 `待修清单`）。**Lead**：D93–D103 文档、Android 清理、AI 规则整理已完成。
- **锁**：`C:\Users\20823\Desktop\Man本地文件\ai-write.lock`（当前空闲；R21 门中已释放）。
- **D93–D103 核对（2026-12-22，R21 后；用户要求）**：`docs/l9.5/design-docs-reconcile-2026-12-22.md`——D93–D103 决策本体一致（19 §4.16–§4.26、22/24/17/三环/compat/README 已更新；Android 在当前验收/CI/scripts 0 残留）；遗留见上「给主线的说明」：`1.x` 标签未扫全（~148 处/16 文件，13 处高优先）、Android 设计残留 2 处、19/AGENTS 状态行滞后；**均属 Lead 文档，主线未改**。
- **R21 提交/CI**：`cc359043`（代码/测试/文档/证据/台账）+ 状态提交 `27afe491`；`27afe491` 推送后 ci/release **in_progress**（`cc359043` no runs；B3-R22/恢复后回填）；R20 `9fdc3295` ci success、`99abc355` ci+release success。
- **Android**：相关设计/清单/历史条目已删除；不再保留 D100/D18；不得恢复。

## 2. 下一步

1. **主线**：R21 已收口并推送（`cc359043` + 状态提交；CI 异步，待回填）。**先按用户要求核对设计清单/规划清单更新（D93–D103）**：核对 19 §4.16–§4.26、17/22/24/三环/待修/交接/HANDOFF/AGENTS/compat/规划清单之间的一致性，输出核对结果（发现不一致报 Lead/用户；只改主线自己的文件）。
2. **主线**：核对完成后按用户/Lead 指示继续 B3-R22..R40（按台账/GAP 优先级）；主线核心先完成；其他线路后做（D103）。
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
