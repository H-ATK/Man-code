# Man 语言开发 · 待修清单（修复 AI / 支线）

> ⏸ **2026-12-22 14:00 起暂停（用户）**：当前在途修复小步完成+提交后停；不再开新 F/新任务；门中仍只读；晚上由用户恢复。F-01 若已开做，做完当前可提交小步即停；未开做则等晚上恢复。

> 2026-12-22 Lead 整理：只保留修复 AI 范围/当前待修；旧 GL-11 列表、历史 Lead 留言、已重复规则已删（见 AGENTS/三环/19 与 git 历史）。
> 当前：主线 **B4-R3 进行中**（B4 新批 R1–R40；B4-R1 lower 临时复用、B4-R2 resolve 快路径完成 2026-12-22，测试 1749；新台账 `docs/l9.5/mainline-40-rounds-2026-12-22-b4.md`）；修复 AI **已放行开工（F-01 优先；门中只读、门后开工；只修不推新特性）**；F-01..F-04 已放行（F-01 优先；B4-R2 已提交、锁空闲；若 B4-R3 开 gate 则只读）；并行验证/手册/契约工作（非主线）见 `规划清单/Man并行AI分工与协作.md`。
> 许可证：**MITNC-1.0（MIT + NO CLAUDE，SPDX `LicenseRef-MITNC-1.0`）**，见根目录 `LICENSE`；属 source-available，不是 OSI 开源/FSF 自由软件；排除 Anthropic。

> **主线门中（B4-R3，2026-12-22 15:5x）**：主线正在全量门（B4-R3 R-06 最小 CI 接入：`scripts/check.ps1` 新增 `docs contracts + manual examples (GL-05/07)` Step + `ci.yml` Windows step（contract-all -CheckOnly / manual-verify / manual-tutorial-check，blocking）+ M-02 manifest 计数/D103 刷新；不新增核心代码/测试数不变 1749；**全量 `scripts\check.cmd` ~15–20min**）。**修复 AI 只读；并行 AI 只读、不跑 cargo/check.cmd、不抢全量门；门结束主线提交/释放锁后再恢复。**

## 规则（修复 AI）

- 先读 `AGENTS.md`、`HANDOFF.md`、`三环`、本文件；只做本清单列出的修复/支线；不抢主线 P0、不碰主线 WIP/待修以外代码。
- 主线跑全量门/precheck 时**只读待命**：不跑 Cargo/不改共享文件/不提交；门结束再恢复（D91）。
- 共享文件写前抢 `C:\Users\20823\Desktop\Man本地文件\ai-write.lock`；只 `git add` 自己明确拥有的文件；不 `git add -A`；不 force/reset/clean；不替主线提交/回滚；push 只 `main`；不 force。
- 一轮一提交/一验证；独立 small fix 走定向测试 + 必要 precheck；不启动第二套全量门；轮末只清自己启动的进程/孤儿（按 PID/命令行，不全局按名杀）。
- 用户要求“先主线、其他后”时，支线不得提前开工；D103 下 1.0 包含全部支线，不要以 1.x 关闭。
- 已修项立即删除；历史见 `docs/l6/repair-index` / git；勿保留“已修”长列表。
- 停止规则：窗口缓存 > 900M token 即停并交接（原规则保留）。

## 当前待修（修复 AI；按用户/Lead 派单）

> **2026-12-22 新增（verify-release 首期+二期发现；用户已放行开工：F-01 优先、F-02/F-03 随后、F-04 需环境；F-05..F-07 发布线新增；B4-R2 已提交、锁空闲可开工；若 B4-R3 开 gate 则只读；只修不推新特性）**
- [ ] **F-01 发布元数据 D92 修复**：`dist/sbom.ps1`、`dist/linux/make-rpm.py`、`dist/stage/LICENSE` 与旧 zip 内 LICENSE/SBOM 仍写 MIT；应统一 **LicenseRef-MITNC-1.0 / MITNC-1.0**（仓库 `LICENSE` 已是 MITNC），重生成并校验 SBOM/包元数据；不碰语言核心；门中只读。
- [ ] **F-02 发布/安装 smoke 缺口**：升级/降级/回滚/离线/Inno 升级/P0 故障注入 smoke（首期标 MISSING `REL-04`/`REL-07`）；以脚本/清单+可复现证据补齐；破坏性用例只在隔离环境；先写计划/夹具。
- [ ] **F-03 候选发布资产集重建**：`dist/out` full/portable 与 `SHA256SUMS` 不一致、Inno 未列、zip manifest commit 旧；候选 commit 上重建并逐项校验（`scripts/install-verify-artifacts.ps1` 可复用）。
- [ ] **F-04 干净环境实跑回填**：干净 Windows VM / Fedora-RHEL / 干净 Linux VM / 离线 / 升级-降级-回滚；按 `docs/l9.5/verify-clean-vm-playbook-2026-12-22.md` 执行后回填 `docs/l7/acceptance-18.8.md`；需环境 E-01..E-12；未跑不写通过。
- 说明：F-01 最紧急（D92 许可元数据一致性）；F-02..F-04 需按环境/窗口排；**不抢主线 P0/全量门**；需要核心/CI 改动先提 Lead。
- [ ] **F-05 发布 provenance 工件**：随 dev-latest 归档 commit/run id/LLVM 版本/资产 digest/SHA256 校验；来源可复核，不写发布完成。
- [ ] **F-06 候选资产审计步骤**：候选 commit 上运行 `scripts/install-verify-artifacts.ps1 -ArtifactsDir <dir> -ExpectCommit <sha> -Strict` 并存档；不合格不进入 VM/发布。
- [ ] **F-07 发布说明/公告更新**：修正 `release-notes-1.0.md` 历史草案（MITNC、D48 不做签名、Gate-L/真机/平台实况、哈希、回滚）；不写“已发布/可用/真机全验”。
- 说明：F-05..F-07 来自 verify-release 二期；F-01 最紧急；均只修/发布线，不碰语言核心；F-04/F-07 平台环境部分待环境。

- [ ] **DAP 测试偶发超时 flake**：`dap_exception_step_in_then_continue_ends_process`（`recv_timeout(20s)`）与 `dap_pause_during_step_in_into_long_call_then_continue` 在高负载下偶发超时；建议提高等待/预热或重试；不阻塞主线。
- [ ] **临时目录卫生巡检**：强杀/退出残留清理（`lanc lsp`/`lanc dap`/`lanc doctor`/编译/`lanc test`/boot-image 等）；已有多轮清扫，仍开放边界：非 Windows/Linux 平台 `pid_alive` 保守不删、`--emit-asm` 无 `-o` 产物 >15min 可能被清；轮末查残留。
- [ ] **§18.8 安装验收（外部环境）**：干净 Windows VM 双击/UAC/升级；Fedora/RHEL 实机 `rpm`/`dnf`；arm64/网络隔离/target 包 §18.4b/干净 Linux full 独立 VM；已 PASS/PARTIAL 见 `docs/l7/acceptance-18.8.md`；需用户/环境提供。
- [ ] **DAP 长期剩余（GAP-24，主线范围，修复 AI 不单列）**：DWARF CFI/内联帧、跨平台/裸机 DAP、行表回跳等；由主线按 Gate-L 收口（不在本清单开工；列此仅防重复登记）。

## 不在本清单（主线/其他轨道）

- GL-11/GL-04/GAP-03/07/25/28–31、真机/性能/手册/dogfood/契约、编辑器/UI/驱动/Pure/服务器/服务器 1.x、D93–D103 设计/包/验证/兼容/嵌入式烧录：见 `三环`、`19`、各仓规划；不要在本清单重复造列表。

## 指针

- 规则：`AGENTS.md`｜当前：`HANDOFF.md`｜Gate：`三环`｜决策：`设计文档/19`｜历史：`docs/l6/repair-index`、git
