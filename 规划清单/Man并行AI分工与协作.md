# Man 语言开发 · 并行 AI 分工与协作（2026-12-23 17:35 开工；清单冻结）

> **17:35 用户“暂时就先这样。开始动工”：清单冻结、HOLD 解除；各 AI 按总览 §4 恢复工作。** 规则以 `AGENTS.md`/`19`/`三环`/`待修` 为准；当前状态以 `HANDOFF.md`/`规划清单/Man计划总览-2026-12-23.md`（draft）为准。本文件是并行 AI 的唯一分工入口。

## 0. 当前团队/状态（HOLD）

| AI | 角色 | 当前状态/任务 | 可写范围 | 不写/不做 |
|---|---|---|---|---|
| **主线 AI**（外部） | Gate-L 核心主线 | B5-R24 已收口（`c5f02341`，1771）；**B5-R25+ 待主线会话恢复**；HOLD 期间只读 | `crates/**`、主线测试/scripts、`status/manifest.json`、`docs/l9.5/mainline-*`/`gap-*`、`KNOWN_PITFALLS.md` | 不抢/不被抢 gate；不入候选；HOLD 不开始 |
| **修复 AI**（外部，用户已开） | 只负责修 | **HOLD 暂缓**；待修：FI-FIND-01/02（install.sh payload 校验/ENOSPC 半装）、F-02/F-03 余项；F-01 已关闭 | 待修范围内自己文件 | 不推新特性、不抢主线、不接新功能、不改候选/归档；Lead 不再派修复子智能体 |
| **并行 AI-1 `docs-delivery`** | GL-05/06/07 + COMMON-01 | **恢复**：手册/交付索引 D112/D113；QEMU CI 已接入、R-05/F-04 干净 VM 口径；不写通过/发布 | `docs/manual/**`、`docs/l7/dogfood-*`、`dogfood/**`、`docs/l9.5/gl-05/06/07/common-01/parallel-docs-*`、`scripts/manual-*`/`contract-*` | 不碰核心/共享/主线 WIP/状态；不开始 |
| **并行 AI-2 `verify-release`** | GL-09/10/11d + 安装/CI/Linux/真机 | **已提交 `6f169526`**：C03 限定 PASS；FI-FIND 复测 19/19 PASS（repair-485 待交付 hash）；readiness 33/DEFECT 2；29 FI 16/11/2/0；待 Windows 批次（Lead/用户）/repair 交付 hash | `docs/l9.5/gl-09/10/11d/verify/release/parallel-verify-*`、`scripts/verify-*`/`linux-verify-*`/`install-verify-*` | 不改核心/CI/候选/归档/Lead 记录；不开始 |
| **独立评审 `independent-review`** | L2/L3 独立审计 | **HOLD 只读核对**；P10 初步已报；草稿**未定稿/untracked/未提交**：FI-FIND-01 P0（IR-31）/FI-FIND-02 P1（IR-32）/IR-33 P2；IR-30 → CLOSED_BY_REVIEW（P10 草案；文档已补；待定稿落库）；F-04 不变；C+2 阻断/C+3；readiness 待反映 2 gaps | 仅 `docs/l9.5/independent-review-*` | 不改被审对象/核心/共享/CI/台账；不实现；不代签 |
| **Lead** | 协调/设计/评审/集成/文档 | **清单整理中**（AGENTS/HANDOFF/总览/三环/待修/并行/BOMB/全栈/Man-App/暴力测试/README/manifest/Pure） | `AGENTS.md`、`HANDOFF.md`、`规划清单/**`、`设计文档/**`（评审）、`status/manifest.json`（对齐） | 不写 Man 代码 |

**HOLD 期间**：任何 AI 只读核对清单，发现问题报 Lead；**不开始实现/修复/复测/VM/H3/抓包/提交/抢锁**；H3 未启动；原 22:00 排期取消；F-04 已带限制关闭；F-03/F-02/FI/H3/29 FI/P0 OPEN；C+2 非 release-ready；无发布。

## 1. 当前窗口/硬约束

- 工程 **HOLD**（用户 16:50；清单未改完）；H3 未启动/原 22:00 排期取消；qemu=0；不启动新窗口；`ai-write.lock` 由 Lead 编辑清单时按需使用，其他 AI 不抢。
- **清单核对**：只读 `AGENTS/HANDOFF/总览/三环/待修/并行/BOMB/全栈/Man-App/暴力测试/README/19 D108–D111/Pure AGENTS/README`；只报不一致/遗漏；不修改。
- 清单完成/用户宣布“开始”后：按总览 §4 顺序（repair FI-FIND → F-02/F-03 → 主线 B5-R25+/P0 → H3 → Windows FI/C03 → F-03/F-02 → C+2/C+3 → 嵌入式/独立生态/Pure）；HOLD 时一律不做。

## 2. 文件所有权（不重叠）

- `docs-delivery`：`docs/manual/**`、`docs/l7/dogfood-*`、`dogfood/**`、`docs/l9.5/gl-05/06/07/common-01/parallel-docs-*`、`scripts/manual-*`/`contract-*`。
- `verify-release`：`docs/l9.5/gl-09/10/11d/verify/release/parallel-verify-*`、`scripts/verify-*`/`linux-verify-*`/`install-verify-*`。
- `independent-review`：仅 `docs/l9.5/independent-review-*`。
- **共同禁写**：`crates/**`、`status/**`、`KNOWN_PITFALLS.md`、`AGENTS.md`、`HANDOFF.md`、`规划清单/**`、`设计文档/**`、主线 `docs/l9.5/mainline-*`/`gap-*`、`docs/l9.5/evidence-counts.json`、其他产品仓、C/C+1/C+2 归档/候选。
- 需核心/测试/CI/状态改动：写入自己 `parallel-*-requests-*.md` 并报 Lead；Lead 转主线/修复/用户。新文件带范围前缀；不重名。

## 3. 提交/锁/轮末（恢复后适用；HOLD 期间不提交）

- 只 `git add` 自己明确拥有文件；禁 `git add -A`/整目录；只推 `main`；不 force/reset/clean/改 remote；不启 worktree（除非 Lead 批准）。
- 共享文件/提交前确认无主线 `check.cmd`、抢 `ai-write.lock`；用后释放；不杀他人进程；只清自己启动的。
- 提交中文、带范围/证据；不提交/覆盖他人 WIP；HOLD 期间不提交。

## 4. 协作流程（恢复后）

1. 领取：读 `AGENTS/HANDOFF/总览/三环/待修/本文件` + 自己 task；claim task；只读现状（不跑 cargo）。
2. 首期：计划/矩阵 + 至少一项真实产物；不一次做完整个 GL 组。
3. 汇报：文件/证据/commit/阻塞/请求/下一步；Lead 更新共享文档/分工。
4. 验收：Lead/independent 检查范围/证据/未越界；不通过则修正/重分。
