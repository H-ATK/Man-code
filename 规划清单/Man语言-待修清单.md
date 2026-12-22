# Man 语言开发 · 待修清单（修复 AI / 支线）

> ▶ **2026-12-22 18:50 用户恢复（重启后）**：修复 AI 恢复 **F-03 优先**（候选资产重建+Strict），F-02 余项/F-04 随后；门中只读、门后开工；不再自动暂停。

> 2026-12-22 Lead 整理：只保留修复 AI 范围/当前待修；旧 GL-11 列表、历史 Lead 留言、已重复规则已删（见 AGENTS/三环/19 与 git 历史）。
> 当前：主线 **B4-R10 完成（2026-12-22 晚；F-05 接入 `release.yml`（`a2443e97`）：portable + 审计 + provenance；release 验证 run #51068716346@b1d569b8 待回填；QEMU CI Stage 1 观察已绿 #51066915785，Stage 2 待下一轮）→ B4-R11 继续**（F-05 回填；QEMU Stage 2；回主线核心 GAP-25/GAP-03/07、GL-11c/GAP-28；M-01 候选 C；B4 台账 `docs/l9.5/mainline-40-rounds-2026-12-22-b4.md`）；修复 AI
> 许可证：**MITNC-1.0（MIT + NO CLAUDE，SPDX `LicenseRef-MITNC-1.0`）**，见根目录 `LICENSE`；属 source-available，不是 OSI 开源/FSF 自由软件；排除 Anthropic。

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
- [ ] **F-02 发布/安装 smoke 缺口（余项）**：D61/Windows 安装器片 + Inno 升级/回滚片 + `install-manifest.json` 损坏 fail-closed/部分旧安装卸载（470）+ **升级事务化（备份→失败回滚，471）** 已落（`install.ps1` 包校验/manifest 驱动复制/已装 manifest 防御式读取/备份回滚；`inno.iss` `[InstallDelete]`；smoke `install-upgrade-smoke.ps1` 4a–4h / `inno-upgrade-smoke.ps1`；旧代码对照均 FAILED；见 `docs/l7/release-fault-injection-smoke-{d61,inno}.md`）；**+ Linux tar 安装器（473）**：`install.sh` 修 full `lib/` 载荷与 `mans.lock`/`man-env.sh` 漏装（WSL 实装：修前 LLVM 21.1.8/doctor 1e1w、修后 LLVM 23.1.7/0+0/hello/卸载仅留用户文件；`install-smoke.sh` 夹具 ALL PASS；见 `docs/l7/release-fault-injection-smoke-linux.md`）；**+ Linux `install.sh` 升级事务化/多版本升级回滚/故障注入（474）**：已装 manifest 形状校验 + `--force` 备份→失败回滚（`previous install restored`）+ `install-upgrade-smoke.sh`（旧代码对照 FAILED；真实 run-503 tar `--force` 重装/卸载通过；见 `docs/l7/release-fault-injection-smoke-linux.md` §5）；**+ Linux deb 无 root 生命周期（475）**：装 0.1.0（真 CI deb）→ 升 0.1.1（夹具）→ 回滚 0.1.0 → `dpkg -r` 均通过（lanc 23.1.7/doctor 0/0；用户文件保留；fake root）；**+ Inno 卸载器损坏/恢复（475）**：损坏→卸载失败；重装覆盖恢复→卸载零残留（smoke 4i）；**+ D61 空中间目录残留修复 + 硬杀探针（477）**：`Ensure-Dir` 记录全部新建目录组件（卸载仅剩用户文件；旧代码残留 `lib`/`lib\man`/`sub` 等，旧对照 FAILED）；硬杀（TerminateProcess）无自动回滚但备份保留、**手工恢复实测可行**（`docs/l7/release-fault-injection-smoke-d61.md` §3d）；**+ 只读/权限失败与回滚失败路径（478）**：`icacls deny W` → `-Force` 升级 exit 1、`AUTOMATIC RESTORE FAILED; Previous files kept at <backup>`、备份保留、修权限后手工恢复 A hash 全对、卸载仅剩用户文件（`docs/l7/release-fault-injection-smoke-d61.md` §3e）；**+ 硬杀时间点矩阵（479）**：700/1300ms（旧完好）/2300ms（备份+卸载中、A 文件完好但 PATH 条目已移除）/2600ms（A 完好+备份）/5000ms（B 完成）；用户文件始终保留、无自动回滚、备份可手工恢复（`docs/l7/release-fault-injection-smoke-d61.md` §3f）；**剩**：磁盘真满/断电（未测）、**rpm 装/升/回滚（本地环境阻塞；CI 有断言）**、离线、clean Linux VM/arm64（F-04/环境）。
- [ ] **F-03 候选发布资产集（余项；按 D107）**：**本地 pre-audit 已做**：`0c7224aa` Windows 4 资产+stage Strict findings=0；**Lead 下载集 = run 503/`8a7c77e5`**（tar `44352886…`/deb `45fa32cf…`/rpm `bc9c9196…`）Linux 3 资产本机 Strict findings=0（`docs/l6/repair-473-*`；**非 `0c7224aa`、非候选**）；**剩**：Lead 冻结新 C（> `a7ae78bf`，含 `f32dc2ca` 等）→ **F-05/CI 请求已交（476；`docs/l7/release-ci-hook-request-2026-12-22.md`，owner 主线/Lead）** 应用后重发**一致集**（同 C full/portable/Inno+Linux+SHA+provenance）；当前 dev-latest 仍非一致集（portable 旧 12-12、provenance 缺、rolling 移动靶；run 506/`a7ae78bf`）；新 C 上全量 pre-audit/候选审计 + F-04；**476 恢复**：Inno 夹具污染 `dist/out` 已修复（Inno 重建 `788f5538…` 一致、full/portable 未变、Strict audit findings=0、provenance 重生成；见 `docs/l7/release-candidate-assets-2026-12-22.md` §6），**F-01 保持待 verify 复审**。
- [ ] **F-04 干净环境实跑回填**：干净 Windows VM / Fedora-RHEL / 干净 Linux VM / 离线 / 升级-降级-回滚；按 `docs/l9.5/verify-clean-vm-playbook-2026-12-22.md` 执行后回填 `docs/l7/acceptance-18.8.md`；需环境 E-01..E-12；未跑不写通过。
- 说明：F-01 最紧急（D92 许可元数据一致性）；F-02..F-04 需按环境/窗口排；**不抢主线 P0/全量门**；需要核心/CI 改动先提 Lead。
- [ ] **F-05 发布 provenance 工件（余项；CI 挂接请求已交 476）**：生成器 `dist/provenance.ps1` + 步骤 `docs/l7/release-candidate-audit.md` 已落；**CI 挂接请求文档 `docs/l7/release-ci-hook-request-2026-12-22.md`**（`release.yml` 3 处可粘贴改动：portable 构建/上传 + 审计 + provenance 生成/上传 + sums 排除 provenance；本机机制仿真通过）；**owner=主线（release.yml 改动）+ Lead 评审**（HANDOFF 20:2x；时点=B4-R7/下一次 release run）；**剩**：应用该请求并重发一致 dev-latest（portable 新 + `release-provenance.json`），随后 F-03/F-01 复评；修复 AI 未改 workflow。
- 说明：F-05..F-07 来自 verify-release 二期；F-01 最紧急；均只修/发布线，不碰语言核心；F-04/F-07 平台环境部分待环境。

- [ ] **临时目录卫生（余项）**：已清扫 **840 项/≈834.8MB**（>24h 陈旧 597 项 829.7MB + >1h 门残留目录 41 项 2.5MB + >24h 旧日志 202 项 2.6MB；余 32 项均为当日/在跑门产生）；新增可重复 **`scripts/temp-hygiene.ps1`**（模式+年龄阈值+活跃构建守卫+`-WhatIf`/`-Json`；证据 `docs/l6/repair-472-temp-hygiene-2026-12-22.{md,json}`）；**剩**：集成测试固定名 `lanc-<name>`/`man-*` 目录跑测后仍残留（`lanc` 自动清扫仅覆盖 `<pid>` 模式；未逐个改测试清理）→ 跑测后重跑脚本即可（**476 复扫**：`-MinAgeHours 0.5 -DirsOnly` 清 14 项/0.5MB 门残留目录；余 67 项为当日/在跑；JSON `docs/l6/repair-476-temp-hygiene-2026-12-22.json`；**477 复扫**：`-MinAgeHours 0.5 -DirsOnly` 清 60 项/3.1MB 当日门残留目录，余 10 项文件日志；JSON `docs/l6/repair-477-temp-hygiene-2026-12-22.json`）。
- [ ] **§18.8 安装验收（外部环境）**：干净 Windows VM 双击/UAC/升级；Fedora/RHEL 实机 `rpm`/`dnf`；arm64/网络隔离/target 包 §18.4b/干净 Linux full 独立 VM；已 PASS/PARTIAL 见 `docs/l7/acceptance-18.8.md`；需用户/环境提供。
- [ ] **DAP 长期剩余（GAP-24，主线范围，修复 AI 不单列）**：DWARF CFI/内联帧、跨平台/裸机 DAP、行表回跳等；由主线按 Gate-L 收口（不在本清单开工；列此仅防重复登记）。

## 不在本清单（主线/其他轨道）

- GL-11/GL-04/GAP-03/07/25/28–31、真机/性能/手册/dogfood/契约、编辑器/UI/驱动/Pure/服务器/服务器 1.x、D93–D103 设计/包/验证/兼容/嵌入式烧录：见 `三环`、`19`、各仓规划；不要在本清单重复造列表。

## 指针

- 规则：`AGENTS.md`｜当前：`HANDOFF.md`｜Gate：`三环`｜决策：`设计文档/19`｜历史：`docs/l6/repair-index`、git
