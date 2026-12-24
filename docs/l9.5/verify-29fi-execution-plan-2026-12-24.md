# 29 例故障注入（FI）执行计划与结果——C+2 冻结 E2=`be292d70`（verify-release；**2026-12-24 版：H3 完成→E02 EXECUTED；B01/B02/B03/D01 归并→29FI 27/2/0/0；B04 缺陷候选/E03 PARTIAL**；23 版保留）

> 角色：并行 AI-2 `verify-release`（task-14）。依据：用户 2026-12-23 16:15 “全按建议来”（pause lifted）；Lead 指示：29 例 FI 执行计划（0/29）→ 列可执行 vs ENV_BLOCKED/需演练/需用户签；先跑可执行项（与 F-02 断电/磁盘满配合）；**不默认 waiver、P0 不 waiver**；F-04 带限制关闭已签核（`f04-closure-with-limitations-2026-12-23.md`）；F-03 保持 OPEN；C+2 非 release-ready/未发布。

> 机器可读：`verify-29fi-execution-plan-2026-12-23.json`；用例目录保留原样：`verify-fault-injection-cases-2026-12-22.json`。**执行结果**：A 组 `verify-fi-a-group-2026-12-23.{md,json}`；Linux clean VM `verify-fi-linux-vm-2026-12-23.{md,json}` + raw；FI-B07 dnf `verify-fi-b07-rocky10-dnf-2026-12-23.{md,json}` + raw；F-04 关闭证据复核 `verify-f04-closure-evidence-review-2026-12-23.md`。**不写“29/29 通过”。**

## 0. 结果摘要（本轮执行后；不默认 waiver、P0 不 waiver）

- **29 例处置**：EXECUTED_VERIFY **27** / PARTIAL **2** / NEEDS_MAINLINE **0** / NEEDS_DRILL **0**（**B01 手工/B02/B03/D01 归并；余 B04（FI-FIND-05/IR-41 候选；真实路径待测）/E03（PARTIAL）**；**非 29/29**）；**不写 29/29 通过**（C03 已执行限定 PASS；**E01 候选证据已由 B5-R25 `b7ed0596` 重生成 + verify 复核 → EXECUTED**；**E02 → EXECUTED_VERIFY（H3 8h 完成 2026-12-24：5639/5639/0；verify 复核）**；FI-FIND-01/02 修复+clean VM 19/19（交付 `28cecbb6`））。
- **A 组 7/7 PASS**：A01 篡改→sums/strict 拒绝；A02 截断→sums+dpkg -x/tar 失败；A03 sums 篡改→strict 拒绝；A04 C+1 冒充 E2→commit-mismatch（strict+audit-packages）；A05 SBOM 许可篡改→18 findings（基线 0）；A06 禁用内容 0；A07 审计先于 VM 流程。
- **Linux clean VM**：第一轮 49 PASS/4 FAIL（4 FAIL 均为脚本 bug：C04 路径/cwd、D01/4c 冲突路径）→ fix 轮修正；B04 硬断电（安装早期 ~2s）恢复 clean；D03 损坏 manifest 拒绝+恢复；C04 缺 LLVM→doctor rc1/4 errors、`--check` rc0；D04 标记 1/1/1/0；B09 重复卸载/重装/零残留；B10/D02 工程 hash 保留；E04 回滚启动 PASS。**2 个真实 gap**：**FI-FIND-01**（D01：install.sh 不校验 payload 完整性；0 字节 lanc 仍 --force 安装；随后 version 无输出 rc0/doctor rc0；有效包恢复）；**FI-FIND-02**（B08：fresh 安装磁盘满留半装，无 manifest，--uninstall/--force 拒绝，需手工 rm）。
- **FI-B07 PASS**：Rocky 10.3（SELinux Enforcing；dnf 4.20.0）离线本地 rpm `dnf install`/`dnf remove` rc0；E2+LLVM/doctor 0/0/SBOM 两路径/零残留/用户文件保留/AVC=0。
- **H3 8h（2026-12-24 06:02 完成；verify 复核 `verify-h3-overnight-c2-2026-12-24.*`）**：C+2 `be292d70` worktree；5639/5639/0；28803.08s；H3 SOAK PASSED/H3_EXIT=0；5 指标预算内；**200-deep-nesting exit=1 为 stress_h3 显式允许的 0|1（非失败；禁止 101/超时）**；22:00 执行策略/22:01 pwsh 失败→22:02:06 重启成功；主线 B6 并发 29 提交→非静默基准/非性能结论；**E02 → EXECUTED_VERIFY**；**IR-24 建议 CLOSED_BY_REVIEW（带限制；待 P15/Lead）**；H3 不关 IR-29；**不写 29/29**。
- **Windows/Lead 证据映射（20:2x 更新；Lead winfi；verify 复核 `verify-winfi-c3-review-2026-12-23.*`）**：C+3 full/portable/Inno + C+2↔C+3 同版本升级/回滚；B05（卸载零残留/PATH/菜单/重装）/B08（文件占位 exit4 无半装，非真磁盘满/ACL）/B09（缺失 uninstaller→重装修复）/D03（损坏 manifest→安全卸载+未告警观察）/D04（PATH/菜单/注册项）PASS（限定）→ 归并 EXECUTED_VERIFY；B01（silent PASS；交互 UAC 未自动化）/B02/B03（同版本 PASS；0.1.0↔0.1.1 夹具未跑）/E03（缺 LLVM/slim；DLL/CRT/入口未注入）仍 PARTIAL；D01 Windows 回滚失败/B04 Windows 中断未跑；B10 未复跑。**不写 29/29**；IR-35 仍 OPEN。
- **未执行/部分（不默认 waiver、P0 不 waiver）**：**E02-H3 已完成（2026-12-24 06:02；E02→EXECUTED）**；**B04（中断遗留陈旧 unins000/双卸载器；脚本跑陈旧 unins000；真实路径 unins001/开始菜单未测；FI-FIND-05 P2 候选/IR-41 P2 候选；repro v2 待）/E03（ucrt.lib 未触发/ld.lld N/A/DLL N/A；PARTIAL）**；B01/B02/B03/D01 已归并（限定）；**Linux 安装后期中断**（可选）；**物理/arm64/真实断电**（ENV_BLOCKED/用户签）；**Inno 内部**（限制）。**E01 已执行（B5-R25 候选证据；verify 复核）**；**C03 已执行（限定 PASS）**；**P0 不 waiver；不写 29/29**。

## 1. 逐例计划与状态（29 例；执行后）

| ID | 组 | 场景 | P0 | 处置 | Owner | 证据/剩余 |
|---|---|---|---|---|---|---|
| FI-A01 | A | 制品字节被篡改（zip/deb/rpm 改 1 字节） | — | EXECUTED_VERIFY | verify | verify-fi-a-group-2026-12-23.{md,json} |
| FI-A02 | A | 制品截断/损坏（zip/deb/rpm 半包） | — | EXECUTED_VERIFY | verify | verify-fi-a-group-2026-12-23.{md,json} |
| FI-A03 | A | SHA256SUMS 本身错误/与资产不符 | — | EXECUTED_VERIFY | verify | verify-fi-a-group-2026-12-23.{md,json} |
| FI-A04 | A | 旧 commit 资产冒充候选（manifest.commit 不符） | ★静默错值 | EXECUTED_VERIFY | verify | verify-fi-a-group-2026-12-23.{md,json} |
| FI-A05 | A | SBOM/许可元数据与 LICENSE 不一致（如 MIT vs MITNC） | — | EXECUTED_VERIFY | verify | verify-fi-a-group-2026-12-23.{md,json} |
| FI-A06 | A | 禁用内容入包（.git/编辑器/UI库/Pure/系统源码） | — | EXECUTED_VERIFY | verify | verify-fi-a-group-2026-12-23.{md,json} |
| FI-A07 | A | 用未审计/旧资产做 clean-VM 验收 | — | EXECUTED_VERIFY | verify+Lead | verify-fi-a-group-2026-12-23.{md,json} |
| FI-B01 | B | 干净 Windows VM 双击 Inno 安装（免管理员/免 UAC） | ★无法启动 | **EXECUTED_VERIFY** | Lead/用户（手工）+ verify 复核 | `verify-winfi-round2-b01-raw.json`（env.admin=false；手工双击/当前用户/用户观察**未弹 UAC**；prefix/lanc/manifest/unins=True；manifest 0.1.0；E4/LLVM 23.1.7；doctor 0/0；menu3/reg/path1；hello/--run rc0 用户观察）；限：手工观察/单次/截图与 hello 记录在用户/Lead 处 |
| FI-B02 | B | Inno 升级（旧候选→新候选） | — | **EXECUTED_VERIFY** | Lead/用户 + verify 复核 | `verify-winfi-round2-v2-raw.json`：C3 rc0→manifest 0.1.0；**0.1.1 夹具（9856abc1… verify-only）rc0→manifest 0.1.1**；E4/LLVM 23.1.7；doctor 0/0；menu3/reg1/path1 无重复；限：同 E4 payload 仅版本号/elevated token |
| FI-B03 | B | Inno 降级/回滚（新候选→旧候选） | ★无法回滚 | **EXECUTED_VERIFY** | Lead/用户 + verify 复核 | `verify-winfi-round2-v2-raw.json`：0.1.1→0.1.0 rc0→manifest **0.1.0**；E4；doctor 0/0；`B03_uninstall exit0/waited1s/residual 全清`；限：同 payload/elevated token |
| FI-B04 | B | 安装/升级中断（强杀/断电/VM 快照恢复） | ★无法启动 | **PARTIAL（未通过；FI-FIND-05/IR-41 候选）** | verify（Linux）/Lead-用户（Windows）+ verify 复核 | Linux 早期/后期限定；Windows v2：中断遗留**陈旧 unins000**（manifest=false/LLVM 未找到/doctor 4 errors）→重装 rc0 完整且**新建 unins001/注册表→unins001**；脚本硬编码运行**陈旧 unins000**→exit1/90s/残留；D01_clean 非 fresh 也跑陈旧 unins000→exit1；**真实用户路径（注册表 unins001/开始菜单）未测**；fresh 卸载 exit0 全清；`verify-winfi-round2-v2-review-2026-12-24.*`；repro v2 `scripts/verify-winfi-b04-repro.ps1` 待跑；**FI-FIND-05 候选 P2（真实路径失败或残留 unins*→P1；P0 不成立）；IR-41 [P2] 候选 OPEN（P19c 登记/D150）**；B04 不关闭；不轻放；P0 不 waiver |
| FI-B05 | B | 卸载零残留 / PATH 恢复 / 可重装 | — | EXECUTED_VERIFY | Lead/用户（Windows）+ verify 复核/Linux | winfi-c3-windows-2026-12-23.md；verify-winfi-c3-review-2026-12-23.{md,json}；f04-windows-clean-vm-c2-2026-12-23.md; verify-fi-linux-vm-2026-12-23.*；限：PATH 顺序/全部注册表子键未逐字节核 |
| FI-B06 | B | Linux deb/rpm/tar 安装/卸载/升级/回滚 | — | EXECUTED_VERIFY | verify | verify-fi-linux-vm-2026-12-23.{md,json} + raw；verify-f04-candidate-c2-clean-vm-2026-12-23.*; verify-f04-rocky-rhel-clean-vm-2026-12-23.* |
| FI-B07 | B | Fedora/RHEL 真实 dnf 安装/升级/卸载/SELinux | — | EXECUTED_VERIFY | verify | verify-fi-b07-rocky10-dnf-2026-12-23.{md,json} + raw；verify-f04-rocky-rhel-clean-vm-2026-12-23.*（rpm 原生）；余：Fedora 43 dnf 未单独重跑（Fedora 28/0 为 rpm -ivh；RHEL 10 等效 Rocky 10 dnf 已 PASS）；RHEL 9 不支持边界不变 |
| FI-B08 | B | 权限/只读目录/磁盘不足/安装失败 | — | EXECUTED_VERIFY | Lead/用户（Windows）+ verify 复核/Linux | winfi-c3-windows-2026-12-23.md；verify-winfi-c3-review-2026-12-23.{md,json}；verify-c3-clean-vm-2026-12-23.*（真 ENOSPC）；verify-fi-linux-vm-2026-12-23.*；限：Windows 非真磁盘满/ACL/只读（文件占位） |
| FI-B09 | B | 卸载器缺失/损坏/重复卸载 | — | EXECUTED_VERIFY | Lead/用户（Windows）+ verify 复核/Linux | winfi-c3-windows-2026-12-23.md；verify-winfi-c3-review-2026-12-23.{md,json}；verify-fi-linux-vm-2026-12-23.*；限：损坏 uninstaller 未注入 |
| FI-B10 | B | 升级/回滚/卸载不损坏用户工程与数据 | ★数据损坏 | EXECUTED_VERIFY | verify/Lead | verify-fi-linux-vm-2026-12-23.{md,json} + raw；verify-fi-linux-vm-2026-12-23.*; f04-windows-clean-vm-c2-persist-upgrade-2026-12-23.md |
| FI-C01 | C | 离线安装与离线运行（断网） | — | EXECUTED_VERIFY | verify/Lead | verify-fi-linux-vm-2026-12-23.{md,json} + raw；verify-fi-linux-vm-2026-12-23.*; verify-f04-candidate-c2-clean-vm-2026-12-23.*; f04-windows-clean-vm-c2-2026-12-23.md；余：`target add --file` 未演练（不阻断离线安装/运行结论）；物理 air-gap ENV_BLOCKED |
| FI-C02 | C | 运行中断网/无网启动（doctor/hello/LSP） | — | EXECUTED_VERIFY | verify/Lead | verify-fi-linux-vm-2026-12-23.{md,json} + raw；verify-fi-linux-vm-2026-12-23.*; verify-f04-candidate-c2-clean-vm-2026-12-23.*；余：Linux hello build/run TCG 环境限制（release/CI/clean Win11 覆盖） |
| FI-C03 | C | 无强制自动更新/遥测（运行态观察） | — | EXECUTED_VERIFY | verify+Lead | verify-c03-runtime-capture-2026-12-23.{md,json} + raw + verify-c03-static-audit-2026-12-23.json；**PASS 限定**（网络可用+filter-dump pcap+ss 1s；OS 后台 snapd/DNS/NTP 已归因；不宣称绝对零外连） |
| FI-C04 | C | 缺私有 LLVM/CRT（slim/截断包）或依赖缺失 | — | EXECUTED_VERIFY | verify/Lead | verify-fi-linux-vm-2026-12-23.{md,json} + raw；verify-fi-linux-vm-2026-12-23.*; f04-windows-clean-vm-c2-2026-12-23.md |
| FI-D01 | D | 回滚失败（旧资产缺失/损坏/不兼容） | ★无法启动/无法回滚 | **EXECUTED_VERIFY** | verify（Linux）/Lead-用户（Windows）+ verify 复核 | Linux 旧 tar 截断/备份冲突/自动回滚；Windows v2：损坏 C2 exit1→C3 完整；缺失→无操作；合法 C2 rc0→C2 `be292d70`/doctor0；C3 rc0→E4；`D01_uninstall exit0/waited1s/residual 全清`；限：损坏夹具=前1MiB截断/elevated token |
| FI-D02 | D | 回滚后用户数据/工程完整 | ★数据损坏 | EXECUTED_VERIFY | verify/Lead | verify-fi-linux-vm-2026-12-23.{md,json} + raw；verify-fi-linux-vm-2026-12-23.*; f04-windows-clean-vm-c2-persist-upgrade-2026-12-23.md |
| FI-D03 | D | install-manifest 损坏/与文件不一致 | — | EXECUTED_VERIFY | Lead/用户（Windows）+ verify 复核/Linux | winfi-c3-windows-2026-12-23.md；verify-winfi-c3-review-2026-12-23.{md,json}；verify-fi-linux-vm-2026-12-23.*；**IR-38 [P2] OPEN**（P13：损坏 manifest 后 version/doctor 未告警/未检出；Linux/C+3 clean VM 复现待）；Inno 安全卸载 |
| FI-D04 | D | PATH/环境变量/开始菜单残留（升级/回滚后） | — | EXECUTED_VERIFY | Lead/用户（Windows）+ verify 复核/Linux | winfi-c3-windows-2026-12-23.md；verify-winfi-c3-review-2026-12-23.{md,json}；verify-fi-linux-vm-2026-12-23.*；限：PATH 顺序/全部注册表子键未逐字节核 |
| FI-E01 | E | 静默错值回归（-O 级 / Man↔C 差分 / 错编译） | ★静默错值 | EXECUTED_VERIFY | 主线（M-01）+ verify 复核 | `b7ed0596`：conformance ok 15/0/0（108+118=226；target_runs=15）；H2 8/12/6/5；probes 8/0；grammar 5/0；elf_repro equal；`e01-e02-candidate-c2-evidence-2026-12-23.*`；verify 复核 JSON ✓；E02-H3 仍待 |
| FI-E02 | E | 数据损坏/内存安全回归（越界/溢出/未初始化/use-after-move/double-free） | ★数据损坏/静默错值 | EXECUTED_VERIFY | 主线（M-01/M-05）+ Lead/H3 + verify 复核 | `b7ed0596`：cargo 1747/0/6；H1 120；H2 30（seed 2026122301）；fuzz smoke 2000/1000/500；**H3 8h（2026-12-24）：5639/5639/0；5 指标预算内；H3 SOAK PASSED/H3_EXIT=0；200-deep exit=1 允许负例；verify-h3-overnight-c2-2026-12-24.*；限：C+2 E2/非静默并发/单次 8h/IR-28/不关 IR-29；IR-24 建议 CLOSED_BY_REVIEW（待 P15/Lead）** |
| FI-E03 | E | 无法启动（full 包缺 DLL/CRT/LLVM/入口损坏） | ★无法启动 | **PARTIAL** | verify（Linux）/Lead-用户（Windows）+ verify 复核 | Linux：入口 rc127/缺 clang·ld.lld·LLVM doctor/构建可行动；Windows v2：baseline build rc0；A 入口 Start 异常不可执行；DLL=0 static CRT N/A；B 缺 clang doctor 2 errors(D6,D16)+build rc1；C 缺 ld.lld build rc0（Windows 用 lld-link，N/A）；C2 缺 lld-link build rc1；D 缺 LLVM version+doctor 4 errors+build rc1；E 缺 ucrt.lib build rc0（未触发）；F 缺 libvcruntime build rc1；卸载全清；**仍 PARTIAL（ucrt 未验证/ld.lld N/A/DLL N/A/CRT 未逐一；Lead 口径）** |
| FI-E04 | E | 回滚后无法启动（版本回退后环境/数据不兼容） | ★无法启动/无法回滚 | EXECUTED_VERIFY | Lead/verify | verify-fi-linux-vm-2026-12-23.{md,json} + raw；f04-windows-clean-vm-c2-persist-upgrade-2026-12-23.md; verify-fi-linux-vm-2026-12-23.* |

## 2. 批次/执行顺序

- **B0 本轮 verify 可执行项（已执行/正在执行）**（本轮执行（A 组 + Linux clean VM FI；结果见 verify-fi-a-group / verify-fi-linux-vm / 已有 C+2 clean VM/Rocky/Lead 证据））：FI-A01；FI-A02；FI-A03；FI-A04；FI-A05；FI-A06；FI-A07；FI-B04-Linux；FI-B06；FI-B08-Linux；FI-B09-Linux；FI-B10；FI-C01；FI-C02；FI-C04；FI-D01-Linux；FI-D02；FI-D03-Linux；FI-D04-Linux；FI-E03-Linux；FI-E04
- **B1 verify 下一可执行（需排期/窗口）**（待执行（本轮先出 Linux FI 结果后按时间/Lead 指示））：FI-B07 dnf（Rocky 10/Fedora clean VM；离线本地 rpm dnf install/remove）；FI-C03 运行态抓包观察（**已执行 17:35 恢复后：`verify-c03-runtime-capture-2026-12-23.*`；PASS 限定**）
- **B2 Windows clean VM（Lead/用户；20:2x 已跑 Lead winfi；verify 复核 `verify-winfi-c3-review-2026-12-23.*`）**：**已归并** B05/B08/B09/D03/D04 → EXECUTED_VERIFY（C+3 clean Win11：卸载零残留/PATH/菜单/重装；文件占位阻塞 exit4 无半装；缺失 uninstaller→重装修复；损坏 manifest 安全卸载+未告警观察；PATH/菜单/注册项安装/升级/回滚/卸载）；**仍 PARTIAL**：B01（silent PASS；交互双击/UAC 未自动化）、B02/B03（同版本 C+2↔C+3 PASS；0.1.0↔0.1.1 夹具未跑）、B04（Windows 中断未跑）、D01（Windows 回滚失败未跑）、E03（缺 LLVM/slim 已验；DLL/CRT/入口未注入）；B10 未复跑。**不写 29/29**；IR-35 仍 OPEN。
- **B3 主线/夜间（P0；不 waiver）**：FI-E01 候选证据已重生成（B5-R25 `b7ed0596`；verify 复核 → EXECUTED）；**FI-E02：cargo/H1/H2/fuzz smoke 已重生成 + H3 8h 完成（5639/5639/0）→ EXECUTED_VERIFY（verify 复核；2026-12-24）**；**IR-24 建议 CLOSED_BY_REVIEW（带限制；待 P15/Lead）**；H3 不关 IR-29；**不写 29/29**；P0 不 waiver。
- **B4 ENV_BLOCKED / 需用户签（不默认 waiver）**（逐项交用户/Lead 签；不默认 waiver；P0 项不得以 waiver 关闭）：物理/真机、物理 air-gap、真实硬件断电（FI-B04 物理侧）；arm64 clean VM（GHA arm test 仅有）；Inno 内部未读（限制）；Windows 交互 UAC/双击（Lead/用户）；非 P0 的 C03 运行时抓包（若用户签接受静态+离线证据）

## 3. P0 损失映射与当前覆盖（不 waiver）

| 损失 | 用例 | 当前覆盖（本轮/既有） | 仍待（不 waiver） |
|---|---|---|---|
| 数据损坏 | FI-B10、FI-D02、FI-E02 | B10/D02：Linux clean VM 工程 3 文件 sha 逐字节保留 + Lead clean Win11 外部数据保留（已执行；B10 本轮未复跑、不重复计）；**E02：cargo 1747/0/6、H1 120、H2 30、fuzz smoke 2000/1000/500、H3 8h 5639/5639/0（2026-12-24）→ EXECUTED_VERIFY**（verify 复核；IR-24 建议 CLOSED_BY_REVIEW 带限制；待 P15/Lead；H3 不关 IR-29）；**不写全过/29-29** |
| 静默错值 | FI-E01、FI-E02、FI-A04 | A04：C+1 旧资产/commit 不符检出（本轮 PASS）；**E01：C+2 E2 conformance/差分/探针已重生成（B5-R25；verify 复核）→ EXECUTED**；**E02：cargo/H1/H2/fuzz smoke 已重生成 + H3 8h 完成 → EXECUTED_VERIFY**；P0 不 waiver（IR-01/02/03 等 OPEN）；H3 不关 IR-29；不写 29/29 |
| 无法启动 | FI-E03、FI-B01、FI-B04、FI-D01、FI-E04 | E04：Lead clean Win11 回滚可启动 + Linux 回滚 PASS（EXECUTED）；E03：full 缺 LLVM/portable slim 可行动错误（PARTIAL；DLL/CRT/入口未注入）；B01：silent 非管理员 PASS（PARTIAL；交互 UAC 未自动化）；B04：Linux 早期+后期（限定）；Windows 中断未跑（PARTIAL）；D01：Linux 旧 tar 截断/备份冲突/自动回滚；Windows 回滚失败未跑（PARTIAL）；**P0 不 waiver** |
| 无法回滚 | FI-B03、FI-D01、FI-E04 | B03：Lead clean Win11 同版本回滚（C+3→C+2；E4→E2）PASS（PARTIAL；0.1.0↔0.1.1 夹具未跑）；E04：Lead+Linux 回滚后可启动 PASS（EXECUTED）；D01：Linux 旧 tar 截断保持 C+2 可用/备份冲突 nothing changed；**Windows 回滚失败路径未注入（PARTIAL）**；**P0 不 waiver** |

## 4. 发现（Lead 处置已落：`c2ba40e0`；独立 P9 `8c4550f3`）

> **Lead 处置（2026-12-23 16:5x）**：**FI-FIND-01** 按**阻断/P1-or-P0-candidate 待 independent（P10）定级**（**不写“非 P0”轻放**）；**FI-FIND-02** → **F-02**；**待修已登记，repair owner（用户已开修复 AI；Lead 不派修复子智能体）**；F-04 记录 §1.4 更新为“Linux 子集已做（含 gaps）；Windows/物理/安装后期未做”（Lead `c2ba40e0`）；**F-04 = CLOSED_WITH_LIMITATIONS（用户签核 + independent P9 `8c4550f3`；非全过）**；**F-03 保持 OPEN**；C+2 非 release-ready/未发布。**verify 待命**：repair 修复交付后 clean VM 复测 FI-FIND-01/02；Linux 安装后期中断补测（可选/排期）；C03 抓包窗口；Windows clean VM FI 批次（Lead/用户）；E01/E02 P0（主线/H3 22:00）。

| 发现 | 案例 | Lead 处置/级别 | 摘要 | 恢复/处置 |

| 发现 | 案例 | 级别 | 摘要 | 恢复/处置 |
|---|---|---|---|---|
| FI-FIND-01 | FI-D01 | **阻断/P1-or-P0-candidate 待 independent P10 定级（不写“非 P0”轻放）** | install.sh 升级/回滚不校验 payload 完整性：0 字节旧 bin/lanc 仍 --force rc=0；随后 lanc --version 无输出 rc0（bash ENOEXEC 回退）、doctor rc0 → 静默损坏安装 | 有效包 --force 重装恢复（实测）；tar 级损坏已在解包捕获；**待修已登记；repair owner；修复后 clean VM 复测（截断 payload 拒绝/恢复/无静默损坏）**；F-02/F-03 |
| FI-FIND-02 | FI-B08 | **F-02 待修（已登记；repair owner）** | Linux fresh 安装磁盘满（220MB loop）：ENOSPC rc1，但留半装（无 manifest）；--uninstall/--force 拒绝并要求手工 rm -rf | 手工清理（错误消息给出路径）→ 重装；**待修：fresh 失败清理/事务化/半装可安全卸载或显式修复；修复后 clean VM 复测（ENOSPC 半装清理/安全卸载）** |
| FI-FIND-03 | FI-B04 | 限制 | 硬断电强杀点约 2s（安装早期）→ 无半装；恢复 clean；未覆盖安装后期中断 | 后期中断/Windows 中断余项 |
| FI-FIND-04 | FI-D01/4c | 说明 | 备份阶段冲突→“nothing changed” rc1（fail-safe）；copy 阶段失败自动回滚由 repair 474/478 runner 覆盖；真实同清单资产冲突先 backup 阶段失败 | runner 不等价 clean VM；Windows 待 Lead/用户 |

## 5. 需用户/Lead 签或排期（不默认 waiver）

- 物理/真机、物理 air-gap、真实硬件断电（ENV_BLOCKED；不宣称）
- arm64 clean VM（未跑；不宣称）
- Windows 交互 UAC/双击与 Windows 注入项（Lead/用户 VM 窗口）
- Inno 内部未读（限制保留）
- C03 运行时抓包（若不做，需用户/Lead 明确接受“静态审计+离线无外连”为限，不默认 waiver）
- E01/E02：E01 已执行（B5-R25 候选证据）；**E02 已执行（B5-R25 + H3 8h 2026-12-24：5639/5639/0；verify 复核 → EXECUTED_VERIFY）**；H3 不关 IR-29；P0 不 waiver

## 6. 不宣称/边界

- 不写“29/29 通过/已执行”；不把 partial 写成 pass；不把 runner/夹具当 clean VM；不把 tree-equiv 当候选重生成；不写 C+2 release-ready/F-04 全过/Gate-L/1.0/发布
- F-04 带限制关闭：用户已签核（`f04-closure-with-limitations-2026-12-23.md`）；verify 证据复核 `verify-f04-closure-evidence-review-2026-12-23.md`（不代签；待 independent/Lead）；**F-03 保持 OPEN**；C+2 冻结 E2、非 release-ready/未发布；C/C+1/C+2 归档不动；B5 不入；H3 8h 由 Lead 今晚 22:00 后台（verify 不启动）。

---

## B5-R25 回填（2026-12-23 18:3x；`b7ed0596`；verify 复核）

- **E01 → EXECUTED_VERIFY**：候选 E2 `be292d70` 证据重生成（conformance ok 15/0/0；108+118=226；target_runs=15；H2 8/12/6/5；probes 8/0；grammar 5/0；elf_repro equal；`e01-e02-candidate-c2-evidence-2026-12-23.*`）；verify 复核 JSON ✓。
- **E02 → EXECUTED_VERIFY（2026-12-24）**：cargo 1747/0/6；H1 120；H2 30；fuzz smoke 2000/1000/500；**H3 8h 已完成（5639/5639/0；28803.08s；H3 SOAK PASSED/H3_EXIT=0；verify 复核 `verify-h3-overnight-c2-2026-12-24.*`）**；IR-24 建议 CLOSED_BY_REVIEW（带限制；待 P15/Lead）；H3 不关 IR-29。
- **计数：EXECUTED_VERIFY 17 / PARTIAL 12 / NEEDS_MAINLINE 0 / NEEDS_DRILL 0**；仍**不写 29/29**；P0 不 waiver；B5 不入 C+2/C+3；C+2 保留；C+3 E3 `f989ef49` 待资产；P10/P11 定最终。

---

## IR-36 / IR-37 / P11 更新（2026-12-23 20:2x；verify）

- **E3 作废**；C+3 = **E4 `9b504a93`**（D115/D116/D117；D116 本地重打 10 项归档 `candidate-c3-9b504a93`；clean VM 19/19）；P11 `b831db43`（IR-31/32/33/34 CLOSED_BY_REVIEW；IR-35 OPEN；IR-36 已还原+复核；IR-37 已更正）；C+3 未冻结/未 release-ready/未发布（冻结待 IR-37/P12；发布由用户）。
- **IR-36**：C+2 归档/audit/fixtures a01/a02 `SHA256SUMS` 18:23–20:07 被 repair-487 干跑经硬链改动（verify 未写；18:20 干跑 temp 副本）；20:07 还原 514B/88ff；verify 复核 ARCHIVE 9/9 bad=0、Strict OK/0、sums 5/5+3/3、provenance 一致、硬链断、a01/a02 副本复跑检测成立；**C+2 保留 DEFECT 2 + IR-36 注**；C+2 归档/fixtures 后续只读；29FI 计数仍 **17/12/0/0**（E01 EXECUTED/E02 PARTIAL；C03 限定 PASS）。
- 证据：`verify-ir36-c2-archive-recheck-2026-12-23.*`、`verify-ir36-a01a02-rerun-2026-12-23.txt`、`verify-ir36-c2-strict-2026-12-23.json`、`verify-ir36-a01-strict-2026-12-23.json`、`verify-ir36-a02-strict-2026-12-23.json`。

---

## Windows clean Win11 C+3/FI 归并（2026-12-23 20:3x；Lead winfi + verify 复核）

- **环境**：`Man-F04-Win11-BIOS`（Win11 LTSC Eval 26100；user `man` 非管理员；**同一 VM 清理 baseline（非全新快照）**；在线 Ethernet Up/未抓包）。**verify 只读复核 Lead raw**（`winfi-c3-windows-result/extra-result` + logs；`verify-winfi-c3-review-2026-12-23.{md,json}`）；未重跑 Win11。
- **结果**：C+3 full **PASS**（E4/LLVM 23.1.7；doctor 0/0；new/check/build/hello 0）；portable **PASS**（slim 预期 doctor 1/3 errors）；Inno **C+2→C+3→C+2→C+3** 升级/回滚 exit0（C2/C3/C2/C3；doctor 0/0）；**B05/B08（文件占位 exit4 无半装，非真磁盘满/ACL）/B09（缺失→重装修复）/D03（安全卸载+损坏 manifest 未告警观察）/D04（PATH/菜单/注册项）PASS（限定）**；B01（silent PASS；交互 UAC 未自动化）/B02/B03（同版本 C+2↔C+3；0.1.0↔0.1.1 未跑）/E03（缺 LLVM/slim；DLL/CRT/入口未注入）**PARTIAL**；**D01 Windows 回滚失败/B04 Windows 中断未跑**；B10 未复跑。
- **归并**：B05/B08/B09/D03/D04 → **EXECUTED_VERIFY**；**29FI = 23 EXECUTED_VERIFY / 6 PARTIAL / 0 / 0**（2026-12-24；H3 完成→E02 EXECUTED；历史 22/7；剩余 B01/B02/B03/B04/D01/E03）；**不写 29/29**；P0 不 waiver；IR-35 **仍 OPEN**（非 GHA/本地重打、musl/C+2 LLVM、Rocky/RHEL/Fedora 未复测、非全新快照/在线未抓包、版本夹具/D01/B04/E03 注入）；F-02/F-03 OPEN；F-04 不变；**C+3 冻结候选（D119；非 release-ready/未发布；发布由用户；当前不建议发布）**。
- 证据：`winfi-c3-windows-2026-12-23.{md,log.txt}`、`winfi-c3-windows-result-2026-12-23.json`、`winfi-c3-windows-extra-result-2026-12-23.json`、`verify-winfi-c3-review-2026-12-23.{md,json}`；raw `C:\ManVM\winfi-c3*`。
- **P13（`f8811bdb`）**：冻结核实成立；Windows FI 审阅通过（限定）；**IR-38 [P2] OPEN**（D03 未告警；Linux/C+3 clean VM 复现待）；IR-35 OPEN；29FI 归并 **22/7/0/0**（已做；B05/B08/B09/D03/D04→EXECUTED；B01/B02/B03/B04/D01/E03/E02 PARTIAL）；不写 29/29。
- **D121 用户发布冻结**：设计彻底完成前不发布/不上传 C+3/不对外宣告；C+3 仅内部冻结候选；29FI 27/2/0/0（2026-12-24；H3 已完成；历史 22/7；非 29/29）、IR-35/IR-38 与 F-02/F-03 收口继续；P0 不 waiver；L2。
- **D124（最终口径；承 D121–D123）**：只停 GitHub Release（其他 GitHub 正常上传）；内部包仅本地；C+3 内部冻结候选；29FI 27/2/0/0（2026-12-24；H3 已完成；历史 22/7；非 29/29）、IR-35/IR-38、F-02/F-03 收口继续；P0 不 waiver；L2。
- **IR-38 Linux 复现（`verify-ir38-linux-d03-repro-2026-12-23.*`）**：Linux/C+3 clean VM 损坏已装 manifest → `--version`/`doctor` 均 rc0 不告警（跨平台）；plain `--uninstall`/C+2 `--force`/E4 `--force` 重装均 fail-closed rc1（提示手工删除；无静默删除/半删）；Windows Inno 卸载安全；**IR-38 仍 OPEN（P2；非 P0/P1）**；不阻断 C+3 冻结/FI 闭合；**D125/D126**：彻底弄完前不上传 Release 包；release.yml 已停（`56b9f52b`）；其他 GitHub 正常；内部包仅本地；正式发布再恢复；**29FI 22/7/0/0（非 29/29）**；P0 不 waiver；L2。

---

## H3 8h overnight 复核（2026-12-24 06:0x；verify task-22；`verify-h3-overnight-c2-2026-12-24.*`）

- **证据**：全量 JSON `h3-soak-night-c2-2026-12-23.json`（19,905,568B；SHA256 **`8d71f211…`**）+ 日志 `h3-overnight-c2.log.txt`（606,149B；SHA **`30aa0fcb…`**）+ 原 UTF-16 log + 失败启动日志 + SHA256SUMS（5/5 匹配）；归档 `C:\Users\20823\Desktop\Man大文件\h3-2026-12-23\`；20MB 不入库。
- **核对**：schema `man-h3-soak/1`；started `2026-12-23T22:02:07.908+08:00` → ended `2026-12-24T06:02:10.986+08:00`；`total_elapsed_s=28803.08`（=8h+3.08s）；iterations **5639**；passed **5639**；failed **0**；iter exit **全 0**；5 指标齐全；逐轮 200-deep exit=1（**脚本允许 0|1**；非失败）；日志去 NUL：5639 ok=True、0 fail/OVER-BUDGET/panicked、**H3 SOAK PASSED**、**H3_EXIT=0**；worktree `candidate-c2-work @ be292d70` clean。
- **启动/并发**：22:00 执行策略/22:01 pwsh 失败（失败日志 START/空 H3_EXIT）；22:02:06 重启成功（D136）；主线 B6 22:10–06:01 共 29 提交并发 → **非静默基准/非性能结论**；H3 跑 C+2 E2（非 C+3/E4 重跑）。
- **结论（建议；待 independent P15/Lead）**：**E02 → EXECUTED_VERIFY**；**IR-24 建议 CLOSED_BY_REVIEW（带残余限制）**；**29FI 27/2/0/0（非 29/29）**；readiness c3 计数 4/24/0/4/1/0 不变；**H3 不关 IR-29**；IR-35/38/39/28 OPEN；C+3 内部冻结/不发布；P0 不 waiver；L2。

---

## task-24 并行执行（2026-12-24 07:3x–07:5x）：C03 C+3 抓包 + E03-Linux 注入 + Windows round2 夹具/runbook

- **C03 C+3 抓包（`verify-c03-c3-capture-2026-12-24.*`）**：clean VM C+3；pcap 142 包：pre-arm 119（OS boot/settle：DHCP/DNS `api.snapcraft.io`/`changelogs.ubuntu.com`/`ntp.ubuntu.com`、HTTPS Canonical）；**静止窗口 23 包仅 IPv6 NTP/DNS（ntp.ubuntu.com）**；**IPv4=0；IPv4 egress-deny+LOG 生效（EGRESS 0 尝试）**；**IPv6 未阻断**（iptables IPv4-only）→ **不写绝对零外连**；无 lanc/安装器外连；`new/--check` rc0；`--run` clean VM 缺 crtbeginS.o/-lgcc（环境限制）；**C03 仍 EXECUTED_VERIFY（限定）**。
- **E03-Linux 注入（`verify-e03-linux-entry-llvm-2026-12-24.*`）**：入口损坏 rc127；缺 clang→doctor rc1/2 errors + build `跑不了 clang` 可行动；缺 ld.lld→build `posix_spawn failed`；缺 LLVM→version `LLVM 未找到`+doctor rc1/4 errors+build rc1；恢复/卸载零残留。**E03 仍 PARTIAL**（Windows DLL/CRT/入口待窗口）。
- **Windows round2 窗口就绪**：夹具 `Man大文件\winfi-round2-2026-12-24\`（**0.1.1 verify-only 夹具 `9856abc1…`**、C3/C2/C2-CORRUPT/full/portable；SHA256SUMS/README）；`scripts/verify-winfi-round2.ps1`（B02/B03/B04/D01/E03-Windows 自动；B01 `-CollectB01`）+ `run-winfi-round2.cmd` + `verify-winfi-round2-runbook-2026-12-24.md`；**待 Lead/用户 Win11 窗口（约 3–6 分钟 + B01 手工双击/UAC）**；**0.1.1 夹具=同 E4 payload 仅版本号；不进 C+3/不发布**。
- **F-03/F-02**：`verify-f02-f03-remaining-2026-12-24.md`；仍 OPEN；不擅自关；29FI 27/2/0/0（不写 29/29）；P0 不 waiver；L2。

---

## Windows round2：B01 手工 + v2 重跑归并（2026-12-24 08:3x–08:4x；`verify-winfi-round2-v2-review-2026-12-24.*`）

- **B01 → EXECUTED_VERIFY（限定）**：手工非管理员（env.admin=false）双击 C3、当前用户安装、**用户观察未弹 UAC**；manifest 0.1.0/E4/LLVM 23.1.7/doctor 0/0/menu3/reg/path1；hello/--run rc0（用户观察）；限：手工/UAC 用户观察/单次/截图与 hello 记录在用户/Lead 处。
- **B02 → EXECUTED_VERIFY**：0.1.0→0.1.1 manifest；**B03 → EXECUTED_VERIFY**：→0.1.0 且卸载 exit0/1s/全清；限：0.1.1 同 E4 payload（verify-only）/elevated token。
- **D01 → EXECUTED_VERIFY**：损坏 C2 exit1 安全、缺失无操作、合法 C2→be292d70、C3→E4、卸载 exit0 全清。
- **B04 → PARTIAL（未通过；FI-FIND-05 P2 候选 / IR-41 [P2] 候选；不关闭）**：**归因更正（P19c/D150）**——中断遗留**陈旧 unins000**；重装 rc0 完整且**新建 unins001/注册表→unins001**（双卸载器）；v2 脚本硬编码 `unins000` 跑的是**陈旧路径**（exit1/90s/残留）；`D01_clean` 非 fresh 亦跑陈旧 unins000；**真实用户路径（注册表 unins001/开始菜单）未测**；fresh 卸载 exit0 全清；**真实异常=中断遗留部分 uninstaller+重装未清理陈旧 unins000（双卸载器/恢复清理不完整）**；不写"产品卸载失败/重装未修复"；**FI-FIND-05 候选 P2（真实路径失败或残留 unins*→P1；P0 不成立）；IR-41 [P2] 候选 OPEN**；repro v2（枚举 unins*/注册表/开始菜单）待 Lead/用户跑→P19d。
- **E03 → PARTIAL**（覆盖补齐）：baseline build rc0；入口不可执行；DLL N/A；缺 clang/lld-link/LLVM/libvcruntime 检出+可行动；ld.lld N/A（Windows 用 lld-link）；ucrt.lib 缺失未触发；按 Lead 口径仍 PARTIAL。
- **29FI = 27 EXECUTED_VERIFY / 2 PARTIAL（B04、E03）/ 0 / 0**；**不写 29/29**；P0 不 waiver；F-02/F-03 仍 OPEN；IR-35/38/28/29 OPEN；C+3 冻结/不发布；L2。

---

## B04 归因更正（P19c `9cb4c11f` / D150；2026-12-24 09:0x；`verify-winfi-round2-v2-review-2026-12-24.*` 更正版）

- **更正**：v2 中 B04 中断留下**陈旧 `unins000.exe`**；重装已**新建 `unins001.exe` 并更新注册表 `UninstallString→unins001`**（双卸载器）；原 `Uninstall-Product`（L97）与旧 repro（L71）**硬编码 unins000** → 跑的是陈旧路径（exit1/90s/残留）；`D01_clean` **非 fresh**（亦跑陈旧 unins000）；**真实用户路径（注册表 unins001 / 开始菜单 Uninstall 快捷方式）未测**。**不写"重装未修复/产品卸载失败"**。
- **成立的异常**：中断遗留部分 uninstaller + 重装未清理陈旧 unins000（双卸载器/恢复清理不完整）；陈旧 unins000 运行 exit1。**FI-FIND-05 候选 P2（真实路径失败或残留 unins*→P1；P0 不成立）；IR-41 [P2] 候选 OPEN（P19c 登记；Lead D150）**；B04 保持 **PARTIAL+候选、不关闭**。
- **repro v2**：`scripts/verify-winfi-b04-repro.ps1`（PS parse OK；已复制夹具目录）：枚举 `unins*.exe/.dat`（size/SHA）；读注册表 `UninstallString`/开始菜单快捷方式；fresh 对照；Scenario A=late-kill→重装→陈旧 unins000 对照→**注册表 unins001 卸载**；Scenario B=late-kill→重装→**开始菜单快捷方式卸载**；记录 residual/unins* 残留；断言 clean baseline。**旧 repro（08:36；硬编码 unins000）仅复现陈旧路径，作对照；结果回后照收**。
- **验收/定级（P19d）**：真实路径干净且无 unins* 残留→P2；真实路径 exit≠0 或残留 `unins*`→**P1**；B04 不关闭；不写 29/29；P0 不 waiver；F-02/F-03 仍 OPEN；C+3 冻结/不发布；L2。

---

## B04 v4 结果 + v22（2026-12-24 12:4x）

- **v4 A/B 确证 P1 条件**：A 注册表 unins001 exit0/20s；B Start Menu target=unins001 exit0/20s（interactive_click=false）；reg/menu/PATH 清；**残留 unins000.dat(0B)+unins000.exe(4,452,610B)+prefix**；Inno 145×3/`Removed all? Yes`；fresh clean；stale unins000 exit1；raw 归档 `b04-repro-v4/final/`。
- **定级**：**FI-FIND-05 = P1；IR-41 = P1 OPEN（不关闭）**；**P0 不成立**；**B04 保持 PARTIAL+候选**；不写"产品卸载失败/重装未修复"（unins001 卸载成功；问题=陈旧 unins000* 未在重装/恢复时清理/双卸载器/恢复清理不完整）；**repair task-36** 修复后 verify 复跑 v4 A/B 验证零残留；P19e。
- **v22（P19d/P20 采纳）**：**v22（P19d/P20 采纳，independent c43e4b7b）**：41 发现 / CLOSED 24 / OPEN 8（P0 3：IR-01/02/03；**P1 1：IR-41**；P2 4：IR-28/29/35/38）；**FI-FIND-05 P1；IR-41 P1 OPEN**；B04 保持 PARTIAL+候选；P0 不成立；repair task-36；P19e。
- 29FI 27/2/0/0、readiness 4/24 不变；F-03/F-02 OPEN；不写 29/29；P0 不 waiver；L2。

---

## IR-42 [P0] OPEN（R-12/R20 回归）— 非 29FI（2026-12-24 13:0x）

- **IR-42 [P0] OPEN**：R-12（同函数 Vec 元素借用 + R18 字段到字段 Vec → 旧 a3 误报 FP + 新 b3 接受 exit0 unsound FN）；R20 回归高置信；P20 `a78dbcee` 独立复现；**R20 CI/回填暂缓/无 backfill；R20 不计 clean 收口；若回填须标 IR-42**；R21 hotfix WIP（check.rs +45 未提交；12:26:41 快照 11/11 符合正确语义——临时观察非验收）；待 R21 提交+回归测试+门/CI+independent；GAP-03/GL-11c OPEN；P0 不 waiver。
- **29FI 不变**：27/2/0/0（B04、E03 PARTIAL）；R-12/IR-42 属 GAP-03/GL-11c，不属 29FI；B04 task-36 WIP（inno.iss +10 `unins???.exe/.dat` 清理；未提交）；IR-41/FI-FIND-05 P1 OPEN 不关闭；P20b 待；C+3 E4 9b504a93 不含 R16–R20 不受影响；F-03/F-02 OPEN；不写 29/29；P0 不 waiver；L2。
- 证据：`verify-r12-ir42-r20-2026-12-24.{md,json}`、`verify-r12-ir42-r21-wip-2026-12-24.{json,raw.txt}`、`scripts/verify-r12-ir42-repro.ps1`、`scripts/verify-r12-cases/`。

- **R21/P20b 更新（2026-12-24 13:4x）**：R21 `4c6c80c2` 已提交/门过；verify R21 构建 12:29:00 在 11 用例 **11/11 正确**（正式验收证据）；R21 CI/回填待；R20 CI run success 但 HOLD/不 backfill/不 clean；归因冲突待 independent P21；IR-42 仍 OPEN；**29FI 27/2/0/0 不变**（R-12/IR-42 属 GAP-03/GL-11c 非 29FI）。B04 repair-496 证据已审（31 ALL PASS；full TEMP `feb2fe1d…` A/B/fresh 零残留）；**P20b 干净 VM 待跑**；B04 保持 PARTIAL；IR-41/FI-FIND-05 P1 不关闭；C+3 不受影响。

- **P21 定论（2026-12-24 13:2x）**：IR-42 **非 R20 回归**（P20 撤回；R5 `c318feaa` + R1 `4eec1911` 既有；R18 依赖；R18/R19/R20 受影响；R20 非引入者）；R21 修复 verify 11/11 + P21 24/24；**IR-42 仍 OPEN**（R21 CI run 51512273795 in_progress/回填待；docs R-12 更正；R18/R19 确认或代码链接受；P21b）；R20 HOLD/不 backfill/不 clean；**29FI 27/2/0/0 不变**（R-12/IR-42 属 GAP-03/GL-11c 非 29FI）；B04 P20b 待跑；C+3 不受影响；P0 不 waiver；L2。

- **R21 CI + P20b（2026-12-24 13:2x）**：**R21 CI run 51512273795 completed/success**（4 job 全绿）+ 回填 `dd410ec0`；R20 无 backfill/HOLD；归因/docs 更正 `d83dba06`（非 R20）；**IR-42 仍 OPEN**（剩 R18/R19 复现确认或代码链接受 + P21b/Lead）。**B04 P20b clean-VM PASS 4/4**（Fresh/A/B/L；单个 `unins000`；reg/菜单 target=`unins000.exe`；卸载 exit0；prefix/unins/menu/reg/path 全清；fresh clean；L 旧 C3→新装单一 000）；**B04 保持 PARTIAL+候选；IR-41/FI-FIND-05 P1 不提前关闭**（待 independent P20b/Lead/C+4/关闭流程）；**29FI 27/2/0/0 不变**；C+3 不动；P0 不 waiver；L2。

---

## P21b 闭环 / 29FI 28/1（2026-12-24 13:4x；`0693c4c3` / D165 `674952be`；verify 同步）

- **29FI 采纳 28/1/0/0**：B04 修复后构建（`feb2fe1d…`）→ **EXECUTED_VERIFY**（限定：clean Win11 VM P20b Fresh/A/B/L 4/4 + Legacy；**非 C+3/E4**；TEMP full）；**E03 仍 PARTIAL**（唯一 PARTIAL）；**非 29/29**；**C+3/E4 旧构建 B04 仍 PARTIAL**（旧 C3；C+3 冻结未重打；不回溯）；**C+4 待用户拍板**；B04 非 29/29。
- **IR-41 → CLOSED_BY_REVIEW（P1）；FI-FIND-05 关闭；IR-42 → CLOSED_BY_REVIEW（P0）**（P21b；R18/R19/R20 5/11、R21 11/11；非 R20；R21 CI success+回填；docs 更正）；**v26 42/CLOSED 26/OPEN 7（P0 3：IR-01/02/03；P1 0；P2 4）**；readiness c3 **4/24 不变**；F-03/F-02 OPEN；P0 不 waiver；L2。
- **R22**：`a62031e6` 门 910.1s/1796（borrow 64；无核心改动）；CI run `51517506048` 待回填（回填后核仅 ci）；R20 HOLD；**P21c 待 R22 CI/C+4**。

---

## C+4 独立口径（2026-12-24 14:4x；task-48；用户暂停）

- **C+4 29FI = 28/1/0/0**：B04 fixed-build → EXECUTED_VERIFY（C+4 clean VM P20b 4/4 + Legacy；限定；非 C+3）；E03 PARTIAL；**非 29/29**；**C+3/E4 旧构建 B04 PARTIAL 保留**（旧 C3；不回溯）；C+3 29FI 28/1 保留。
- **readiness c3 4/24 保持**；C+4 独立 4/24/0/4/1/0；C+4 非 release-ready；F-03/F-02 OPEN；R-03/R-11 记录；IR-28/29/35/38 OPEN；P0 不 waiver；不发布；L2。
- **Pending**：Linux clean VM phase2（phase1 staged；未跑；暂停不启新 VM）；rpm 原生/离线（NOTE/ENV）；independent P21c/Lead C+4 验收与 29FI/readiness 最终采纳。不代签；暂停，恢复需用户明确指令。

---

## D176 更新（2026-12-24 18:1x）：Linux clean VM PASS；IR-43 [P0] → C+4 不可验收/final DEFERRED

- **C+4 29FI = 28/1/0/0 为安装/执行事实证据**（B04 fixed-build C+4 PASS；E03 PARTIAL；非 29/29；C+3 旧 B04 PARTIAL 保留；C+3 29FI 28/1 保留）；**不是 C+4 验收**；C+4 含 IR-43 [P0] → 不可验收/非 release-ready/不可关闭；final DEFERRED；不重打；P0 不 waiver。
- **Linux clean VM PASS 43/0/1**（tar/deb/install.sh 安装/卸载/零残留/SBOM/sums；QEMU TCG/Ubuntu 24.04.5；phase2 `-nic none`；rpm NOTE/ENV）；readiness c3 4/24 保持；C+4 独立 4/24；v29 44/CLOSED 27/8（P0 4 含 IR-43）；IR-44 CLOSED_BY_REVIEW；R23 WIP 未触碰；不发布；L2；待 independent/Lead + R23 修复。
