# Man 语言开发 · 并行 AI 分工与协作（2026-12-22 Lead）

> 用户 2026-12-22 授权：**直接派两个 AI 共同推语言主线**；现有修复 AI **只负责修**（同日已放行 F-01 开工）；随后批准**再派一只独立评审 AI**（L2/L3）。本文件是并行 AI 的唯一分工/协作入口；规则仍以 `AGENTS.md`、`19`、`三环`、`待修` 为准。

## 0. 当前团队

| AI | 角色 | 当前任务 | 可写范围 | 不写/不做 |
|---|---|---|---|---|
| **主线 AI**（外部，现有） | Gate-L 核心主线 | **B4-R2/40**：GAP-25 resolve 快路径（`gate` 进行中）；后续 R-06 CI 接入 + Linux full/可移植性 spike（用户已批准）；继续 P0 GAP-03/07/25 与 GL-11 核心 | `crates/**`、主线测试/scripts、`status/manifest.json`、`docs/l9.5/mainline-*`、`gap-*`、`KNOWN_PITFALLS.md` | 不被新 AI 抢核心/文件；不被抢 gate |
| **修复 AI**（外部，现有） | **只负责修** | F-01 优先（SBOM/许可 MIT→MITNC）；F-02/F-03；DAP/临时目录/安装；门中只读、门后开工 | 待修范围内自己文件 | 不推新特性、不抢主线、不接新功能任务 |
| **并行 AI-1 `docs-delivery`** | GL-05/06/07 + COMMON-01 文档/交付线 | **task-1**：手册/教程、dogfood、契约生成、COMMON-01 证据 | 见 task-1 / 本文件 §2 | `crates/**`、共享规则/状态、主线 WIP、产品线 |
| **并行 AI-2 `verify-release`** | GL-09/10/11d + 安装/CI/Linux/真机验证线 | **task-2**：验证矩阵、可复现脚本/证据、稳定/发布/环境缺口 | 见 task-2 / 本文件 §2 | `crates/**`、共享规则/状态、主线 WIP、产品线、改 `.github` |
| **独立评审 AI `independent-review`**（用户 2026-12-22 批准；`task-6`） | L2/L3 独立审计 | Gate-L/1.0 就绪度与证据审计；只读；独立于实现/验证 | 仅 `docs/l9.5/independent-review-*` | 不改被审对象/核心/共享/CI/台账；不实现 |
| **Lead**（本会话） | 协调/设计/评审/集成/文档 | 分工、共享文档、冲突裁决、合并/验收、向用户汇报 | `AGENTS.md`、`HANDOFF.md`、`三环`、`待修`、`规划清单/**`、`设计文档/**`（评审） | 不写 Man 代码 |

**并行 AI 不新增产品线任务**：编辑器/Pure/嵌入式/服务器/UI/驱动/兼容/包验证等仍按 D103“主线先、其他后”；新 AI 只推 **Gate-L 语言主线及其交付/验证支撑**。

## 1. 当前窗口（硬约束）

- 主线 **B4-R1 全量门正在进行**（`scripts\check.cmd` 运行中；`C:\Users\20823\Desktop\Man本地文件\ai-write.lock` 由主线占用）。
- **门中/锁占用期间，并行 AI 只读**：
  - 不跑 `cargo`、`scripts\check.cmd`、不重建、不跑全量门/大规模测试/QEMU；
  - 可以读文件、git、现有证据/产物，写**自己范围内**的文档/脚本草稿；
  - **不 commit/push**，直到 Lead 确认门结束/锁空闲，或自己抢到 `ai-write.lock` 且确认无 `check.cmd`。
- 主线门结束后：主线先提交/推送 B4-R1；并行 AI 再按各自范围提交；Lead 更新 HANDOFF/AGENTS/三环/状态并统一汇报。
- **主线优先**：任何并行工作不得阻塞/抢主线；冲突时让主线先过门/提交。

## 2. 文件所有权（不重叠）

- **AI-1 `docs-delivery`**（task-1）：
  - 写：`docs/manual/**`、`docs/l7/dogfood-*`、`dogfood/**`、`docs/l9.5/gl-05-*`、`gl-06-*`、`gl-07-*`、`common-01-*`、`parallel-docs-*`、`scripts/manual-*`、`scripts/contract-*`。
  - 读：`AGENTS/HANDOFF/三环/19/17/22/24`、`docs/manual`、`docs/l7`、现有脚本、主线台账/证据。
- **AI-2 `verify-release`**（task-2）：
  - 写：`docs/l9.5/gl-09-*`、`gl-10-*`、`gl-11d-*`、`verify-*`、`release-*`、`parallel-verify-*`、`scripts/verify-*`、`scripts/linux-verify-*`、`scripts/install-verify-*`。
  - 读：`AGENTS/HANDOFF/三环/19/17/22/24`、`status/manifest`、`docs/l7/acceptance-18.8.md`、现有脚本/CI/安装/证据；**不改** `.github/**`/已有脚本（先提请求）。
- **共同禁写**：`crates/**`、`status/**`、`KNOWN_PITFALLS.md`、`AGENTS.md`、`HANDOFF.md`、`规划清单/Man三环Gate清单.md`、`规划清单/Man语言-待修清单.md`、`设计文档/**`、主线 `docs/l9.5/mainline-*`/`gap-*`、`docs/l9.5/evidence-counts.json`、其他产品仓。
- 需要核心/测试/CI/状态改动：**不要自己改**，写入自己的 `parallel-*-requests-2026-12-22.md` 并汇报 Lead；Lead 转给主线/修复或在窗口内安排。
- 新文件如涉及共享目录，名字必须带自己范围前缀，避免与主线/对方重名。

## 3. 提交、锁与轮末

- 共享文件/提交/跑定向命令前：确认无主线 `check.cmd`，按规则抢 `C:\Users\20823\Desktop\Man本地文件\ai-write.lock`；用后释放。
- **只 `git add` 自己明确拥有的文件**；禁止 `git add -A`/`git add .`/整目录；只推 `main`；不 force / 不 reset / 不 clean / 不改 remote / 不启 worktree。
- 不提交/不撤销/不覆盖他人 WIP（当前主线 WIP：`crates/l-mir/src/lower.rs`、`crates/l-mir/tests/lower.rs`、`docs/l9.5/gap-25-*`、`status/manifest.json`、`KNOWN_PITFALLS.md`、主线台账等）。
- 不杀他人进程；只清自己启动的进程/测试；不按名全局杀。
- 提交信息中文、带范围/证据；本轮只 docs/scripts 范围，不 commit 代码。

## 4. 协作流程

1. **领取**：读 `AGENTS.md`、`HANDOFF.md`、本文件、自己 task；claim task；只读检查现状（不跑 cargo）。
2. **首期产出**：先交计划/矩阵 + 至少一项真实产物；不要只写大计划；不要试图一次做完整个 GL 组。
3. **汇报**：完成首期后向 Lead 汇报：文件路径、证据、commit、阻塞、需要主线/修复的请求、下一步建议；重大阻塞随时消息 Lead。Lead 统一更新共享文档/分工/下一步。
4. **验收**：Lead 检查文件/证据/范围/未越界；通过后派下一阶段；不通过则修正或重分。
5. **变更**：需要改分工/范围/优先级，由 Lead 写入本文件并通知；并行 AI 不自行改共享规则。

## 5. 红线

- 不得宣称 **Gate-L 通过 / 1.0 完成 / 已发布 / 可用 / 已采用**；不得把未跑的环境写成通过；不得手写当前测试/诊断数字；不得把“计划”写成“已完成”。
- 不得把 `1.x/后-BOMB/可选` 重新写进现行设计/规划；不得恢复 Android target/JNI。
- 不得新增 Gate/语法/第六模式；不改 D103 范围；不抢主线。
- 所有产出可复现/可检查；证据路径写清；失败/未做如实写。

## 6. 任务板

- `task-1`：GL-05/06/07 + COMMON-01 文档/交付线（`docs-delivery`）。
- `task-2` / `task-3`：GL-09/10/11d + 安装/CI/Linux/真机验证线（`verify-release`；二期等待门后提交）。
- `task-4` / `task-5`：GL-05/06/07 + COMMON-01 文档/交付线（`docs-delivery`；三期进行中）。
- `task-6`：L2/L3 独立评审（`independent-review`；只读，门后提交）。
- 首期交付后由 Lead 补第二期任务；主线/修复任务仍走 `HANDOFF.md`、`待修清单` 与主线台账。
