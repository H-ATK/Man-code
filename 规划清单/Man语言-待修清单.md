# Man 语言开发 · 待修清单（修复 AI / 支线）

> ▶ **2026-12-23 11:23 用户恢复（“开始。win11 装好了”）；修复 AI 已恢复**：需要修由修复 AI 修（Lead 不再派修复子智能体）；F-04 Windows clean VM 发现 `uuid.lib` 打包缺陷（见下）；C+1 E=`6881e9a3` 冻结（C 归档不动）；F-01 已签核关闭；F-03/F-04/F-02 仍 OPEN。
> ▶ **2026-12-23 11:41 用户已让修复 AI 领修** `dist/package.ps1` 28 release libs 误排（IR-26/27/F-04/F-03/F-02）；Lead 不直接改、不派子智能体；修复 AI 需：复制全部 SDK release libs/显式 debug 清单+clean-SDK link smoke/断言→重打 full/Inno→clean Win11 full+Inno `lanc build hello` PASS→报 commit/资产 hash；Lead 随后开 C+2/C+2 审计/P8。

> 2026-12-22 Lead 整理：只保留修复 AI 范围/当前待修；旧 GL-11 列表、历史 Lead 留言、已重复规则已删（见 AGENTS/三环/19 与 git 历史）。
> 当前：主线 **B5-R24（2026-12-23 暂停前最后一轮）完成**（GL-04a/GAP-03 分配/副作用效果清单补全；测试 1770→1771；全量门尝试1 即通过 14:10:07–14:29:30/1163.8s/1771/0/6/146、QEMU 8/8；R21+R22+R23 CI/release success）→ **⏸ 用户 14:05 指示所有 AI 本轮结束后先暂停；主线 R24 收口后暂停，B5-R25 待恢复（不启动 R25/后续轮/H3/29 FI/F-04 关闭/F-02 新任务）**；B5-R23 完成（GAP-03 引用复制传播 + `&mut` 复制拒绝）；候选 C/C+1/C+2 由 Lead 冻结归档（B5 不入）；F-04 clean Win11 C+2 PASS；F-01 关闭（记录限制）；Gate-L 未过/无发布/1.0 未完成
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
- [ ] **F-04/F-03/F-02 Windows 打包缺陷（2026-12-23 Lead F-04 clean Win11 发现；修复 AI；**482 修复侧完成，剩 clean Win11 复测 + C+2**）**：`dist/package.ps1` 过滤 `-notmatch 'd\.lib$'` 误排 **28 个 release lib**（`Uuid.Lib`、`dxguid.lib`、`dsound.lib` 等；IR-26）→ full/Inno 缺 `uuid.lib`；clean Win11 full/Inno `lanc build hello` → `lld-link: error: could not open 'uuid.lib'`。**482 已修**：`package.ps1` 改显式 debug 清单（仅 `ucrtd.lib`/`libucrtd.lib`）→ `um` 全量 **454**；新增 **full 必需库守卫**（缺 `Uuid.Lib` 等即构建期 throw）；新增 `dist/windows/clean-sdk-link-smoke.ps1`（IR-27：clean-SDK 链接 + 12 核心 release libs/um 计数/必需库断言 + `-WithInstaller` 安装/卸载；**F2P：旧 C+1 full FAIL 14**（`uuid.lib` 缺失 / `could not open uuid.lib`）、**修复 full+Inno ALL PASS 54**）；重建（post-C+1 验证构建；lanc=E；**full `c4582a3d…` 153,576,935B / Inno `727173d5…` 91,177,324B**；stage 477/um 454/uuid 1；`dist/out` 与 C/C+1 归档未动）；fresh `-PackageDir -Strict -ExpectCommit 6881e9a3` → findings=[]；交付 `Man大文件\f04-fix-482\`；证据 `docs/l6/repair-482-*`、`docs/l7/release-clean-sdk-link-smoke.md`、`docs/l7/release-candidate-assets-2026-12-22.md` §8。**剩（owner/verify/环境）**：Lead 定 **C+2**（C+1 + `package.ps1` 修复 + smoke；重打 9 项/Strict/审计/provenance/归档）→ **clean Win11 full+Inno `lanc build hello` 复测**（Lead/verify；修复 AI 未在 clean Win11 实跑）→ independent P8/verify 复审 → F-04/F-03 收口；IR-27 待 independent 复核；升级/回滚/持久 clean Windows/Inno 内部待补；**不静默改 C/C+1**。 **483 复核（Lead 要求「28 libs 在 zip/安装内」）**：旧 C+1 full `um`=426 → 28 个中 0 在/28 缺；修复 full `um`=454 → **28/28 在**；修复 Inno 安装树 `um`=454 → **28/28 在 + Uuid.Lib 在**、安装/卸载 exit0/前缀移除；`clean-sdk-link-smoke.ps1` 新增 `-RequireAll28`（修复 full ALL PASS / 旧 C+1 FAIL 15）；JSON `docs/l6/repair-483-f04-28-release-libs-2026-12-23.json`；证据 `docs/l6/repair-483-f04-28-release-libs-2026-12-23.md`。 **484 交接**：C+2 适用性实测 = C+1 E 树 + 从 `f56194ea` 取 `dist/package.ps1` + `dist/windows/clean-sdk-link-smoke.ps1`（2 files，+237/−1，clean apply）；verify `verify-f04-windows-uuid-lib-fix482-inventory` **verdict PASS**；修复侧可做已尽，剩 Lead C+2 / clean Win11 复测 / verify·independent P8。
- [ ] **F-02 发布/安装 smoke 缺口（余项）**：D61/Windows 安装器片 + Inno 升级/回滚片 + `install-manifest.json` 损坏 fail-closed/部分旧安装卸载（470）+ **升级事务化（备份→失败回滚，471）** 已落（`install.ps1` 包校验/manifest 驱动复制/已装 manifest 防御式读取/备份回滚；`inno.iss` `[InstallDelete]`；smoke `install-upgrade-smoke.ps1` 4a–4h / `inno-upgrade-smoke.ps1`；旧代码对照均 FAILED；见 `docs/l7/release-fault-injection-smoke-{d61,inno}.md`）；**+ Linux tar 安装器（473）**：`install.sh` 修 full `lib/` 载荷与 `mans.lock`/`man-env.sh` 漏装（WSL 实装：修前 LLVM 21.1.8/doctor 1e1w、修后 LLVM 23.1.7/0+0/hello/卸载仅留用户文件；`install-smoke.sh` 夹具 ALL PASS；见 `docs/l7/release-fault-injection-smoke-linux.md`）；**+ Linux `install.sh` 升级事务化/多版本升级回滚/故障注入（474）**：已装 manifest 形状校验 + `--force` 备份→失败回滚（`previous install restored`）+ `install-upgrade-smoke.sh`（旧代码对照 FAILED；真实 run-503 tar `--force` 重装/卸载通过；见 `docs/l7/release-fault-injection-smoke-linux.md` §5）；**+ Linux deb 无 root 生命周期（475）**：装 0.1.0（真 CI deb）→ 升 0.1.1（夹具）→ 回滚 0.1.0 → `dpkg -r` 均通过（lanc 23.1.7/doctor 0/0；用户文件保留；fake root）；**+ Inno 卸载器损坏/恢复（475）**：损坏→卸载失败；重装覆盖恢复→卸载零残留（smoke 4i）；**+ D61 空中间目录残留修复 + 硬杀探针（477）**：`Ensure-Dir` 记录全部新建目录组件（卸载仅剩用户文件；旧代码残留 `lib`/`lib\man`/`sub` 等，旧对照 FAILED）；硬杀（TerminateProcess）无自动回滚但备份保留、**手工恢复实测可行**（`docs/l7/release-fault-injection-smoke-d61.md` §3d）；**+ 只读/权限失败与回滚失败路径（478）**：`icacls deny W` → `-Force` 升级 exit 1、`AUTOMATIC RESTORE FAILED; Previous files kept at <backup>`、备份保留、修权限后手工恢复 A hash 全对、卸载仅剩用户文件（`docs/l7/release-fault-injection-smoke-d61.md` §3e）；**+ 硬杀时间点矩阵（479）**：700/1300ms（旧完好）/2300ms（备份+卸载中、A 文件完好但 PATH 条目已移除）/2600ms（A 完好+备份）/5000ms（B 完成）；用户文件始终保留、无自动回滚、备份可手工恢复（`docs/l7/release-fault-injection-smoke-d61.md` §3f）；**剩**：磁盘真满/断电（未测）、**rpm 装/升/回滚（本地环境阻塞；CI 有断言）**、离线、clean Linux VM/arm64（F-04/环境）。
- [ ] **F-03 候选发布资产集（余项；按 D107；修复侧一致集复核完成 480，剩 owner/verify/环境）**：**一致 CI/dev-latest 集已出**（release run 51068716346 @ `b1d569b8`；full `71f1f384a3f5`/portable 新 `cb3280e84675`/Inno `94a8c4802c83`/tar `802addbf63ab`/deb `9eeb81ae32eb`/rpm `e4415cf14978`/SHA256SUMS `15f87f0db245`/SHA-linux `15cb9514d919`/provenance `3ed9c0e042d8`）；**本机复核（480；`docs/l6/repair-480-*`、`docs/l7/release-candidate-assets-2026-12-22.md` §7）**：provenance commit/run/sums_ok/audit findings=0/is_release=false/is_signed=false、页面/provenance/sums 三方 digest 一致、portable 包 Strict findings=[]、LICENSE MITNC-1.0+SBOM SPDX、slim、lanc commit `b1d569b8`+LLVM 23.1.7/doctor 0/0/hello build+run 0；祖先含 `f32dc2ca`/`a7ae78bf`（C 必要条件）；**F-05 已关闭（480 删）**；**剩（owner/verify/环境，修复侧无动作）**：Lead 冻结候选 C（`b1d569b8` 或更新）→ verify/independent 复评 + F-04 clean VM 用该集 + F-01 复评；大件（full/Inno/Linux）本机未重下（CI 内 `-Strict` findings=0 已记入 provenance + 三方 digest 一致 + 476 本机全量 strict）。
- [ ] **F-04 干净环境实跑回填**：干净 Windows VM / Fedora-RHEL / 干净 Linux VM / 离线 / 升级-降级-回滚；按 `docs/l9.5/verify-clean-vm-playbook-2026-12-22.md` 执行后回填 `docs/l7/acceptance-18.8.md`；需环境 E-01..E-12；未跑不写通过。
- 说明：F-01 最紧急（D92 许可元数据一致性）；F-02..F-04 需按环境/窗口排；**不抢主线 P0/全量门**；需要核心/CI 改动先提 Lead。
- 说明：F-05..F-07 来自 verify-release 二期；F-01 最紧急；均只修/发布线，不碰语言核心；F-04/F-07 平台环境部分待环境。

- [ ] **临时目录卫生（余项）**：已清扫 **840 项/≈834.8MB**（>24h 陈旧 597 项 829.7MB + >1h 门残留目录 41 项 2.5MB + >24h 旧日志 202 项 2.6MB；余 32 项均为当日/在跑门产生）；新增可重复 **`scripts/temp-hygiene.ps1`**（模式+年龄阈值+活跃构建守卫+`-WhatIf`/`-Json`；证据 `docs/l6/repair-472-temp-hygiene-2026-12-22.{md,json}`）；**剩**：集成测试固定名 `lanc-<name>`/`man-*` 目录跑测后仍残留（`lanc` 自动清扫仅覆盖 `<pid>` 模式；未逐个改测试清理）→ 跑测后重跑脚本即可（**476 复扫**：`-MinAgeHours 0.5 -DirsOnly` 清 14 项/0.5MB 门残留目录；余 67 项为当日/在跑；JSON `docs/l6/repair-476-temp-hygiene-2026-12-22.json`；**477 复扫**：`-MinAgeHours 0.5 -DirsOnly` 清 60 项/3.1MB 当日门残留目录，余 10 项文件日志；JSON `docs/l6/repair-477-temp-hygiene-2026-12-22.json`；**480 复查**：`-MinAgeHours 0.5 -DirsOnly` targets=0（83 项为 B5-R1 门刚产生的目录/日志，均 <30min；跑门后重跑即可））。
- [ ] **§18.8 安装验收（外部环境）**：干净 Windows VM 双击/UAC/升级；Fedora/RHEL 实机 `rpm`/`dnf`；arm64/网络隔离/target 包 §18.4b/干净 Linux full 独立 VM；已 PASS/PARTIAL 见 `docs/l7/acceptance-18.8.md`；需用户/环境提供。
- [ ] **DAP 长期剩余（GAP-24，主线范围，修复 AI 不单列）**：DWARF CFI/内联帧、跨平台/裸机 DAP、行表回跳等；由主线按 Gate-L 收口（不在本清单开工；列此仅防重复登记）。

## 不在本清单（主线/其他轨道）

- GL-11/GL-04/GAP-03/07/25/28–31、真机/性能/手册/dogfood/契约、编辑器/UI/驱动/Pure/服务器/服务器 1.x、D93–D103 设计/包/验证/兼容/嵌入式烧录：见 `三环`、`19`、各仓规划；不要在本清单重复造列表。

## 指针

- 规则：`AGENTS.md`｜当前：`HANDOFF.md`｜Gate：`三环`｜决策：`设计文档/19`｜历史：`docs/l6/repair-index`、git
- [ ] **F-02/F-03 新 gap（verify 29 FI `b680d0de`；修复 AI；high；待 independent 定级 P1/P0-candidate）**：
  - **FI-FIND-01（D01）**：`install.sh` 升级/回滚不校验 payload；旧包 `bin/lanc` 截 0 字节仍 `--force` rc0；`lanc --version`/doctor 无输出 rc0 → 静默损坏安装；有效包 `--force` 可恢复；tar 级损坏已捕获。修：安装/升级/回滚前/后校验 payload（哈希/大小/可执行自检），失败 fail-closed、不写半状态；clean VM 复测。
  - **FI-FIND-02（B08）**：Linux fresh 安装磁盘满 ENOSPC rc1 但留半装（无 manifest）；`--uninstall`/`--force` 拒绝 "Refusing to guess..."；恢复=手工 rm -rf。修：fresh 失败清理/事务化/半装可安全卸载或显式修复命令；clean VM 复测。
  - 证据：`docs/l9.5/verify-fi-linux-vm-2026-12-23.*`、`verify-29fi-execution-plan-2026-12-23.*`；不改 C/C+1/C+2 归档/候选；修复后交 verify/independent；**F-03 保持 OPEN；C+2 非 release-ready；无发布；P0 不 waiver**。
