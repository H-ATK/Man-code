# C+4 最终证据汇总与状态（verify；task-48；D176）：证据 PASS（Windows P20b+图标 4/4、archive audit 24/24、Linux clean VM 43/0/1、IR-43 独立复现）→ **C+4 含 IR-43 [P0]：不可验收/不可关闭/final DEFERRED** — 2026-12-24 18:0x

> 触发：D175 恢复（用户 17:17「开工干活」）→ verify 恢复 C+4 Linux clean VM/final；D176（17:2x）主线审计 `3f0c90e2` + independent P22 发现 **IR-43 [P0] OPEN**（条件多候选 `vec_push` FN；R22 代码；C+4 pinned `7539ff37` 含）。**verify 结论：C+4 证据已补齐，但 C+4 受影响 → 不可验收 / 非 release-ready / 不可关闭；C+4 final DEFERRED（待 R23 修复/用户是否新候选 C+5）；不重打 C+4；P0 不 waiver；不发布；L2；不代签。** 对齐 D176、independent P22/P22b、docs task-54、manifest v29。

## 1. C+4 身份（不变；冻结；不重打）

- pinned head **`7539ff37ec5d92394510af6412a2b72883ec8d0b038bd9e731165bb5af0e5866`**（D167/D168）；archive **`Man大文件\candidate-c4-7539ff37`**（35 文件/724,215,396B；**10 items**；`local_build=true`；audit/provenance OK；`R22-CI-BACKFILL-POSTPIN.md`）。
- installer **`ManLang-Setup-0.1.0-x64.exe`** 91,416,132B sha **`9fd24720…`**（最终，不重打）；tar `3482de67…`；deb `230d823e…`；rpm `ca14c317…`；install.sh `38645def…`；full zip `9dda7c0b…`；portable `e1442f45…`。
- 范围=B6 R1–R22 + D153 图标 + B04 fix；**含 R22 代码 → 含 IR-43**；R20 HOLD；R23+ 不在 C+4；C+3 E4 `9b504a93` 冻结/C+2 只读；无 Release/dev-latest。

## 2. verify 证据（均已完成；事实证据，不等于验收）

| 项 | 结果 | 证据 |
|---|---|---|
| **Windows clean VM P20b + 图标** | **PASS 4/4**（Fresh/A/B/L；`failed_checks=[]`；单一 `unins000`；reg/菜单 target=`unins000.exe`；卸载 exit0；零残留；L 旧 C3 中断→C+4 新装→单一 000；图标：man.ico canonical `7b72b228…`、manifest、Docs/Uninstall `IconLocation={app}\man.ico,0`、DisplayIcon、setup/unins bitmap `e5f0438c…`；`lanc.exe` PE 图标未嵌入=已知限制） | `verify-c4-p20b-2026-12-24.{md,json}`；raw `Man大文件\b04-c4-p20b-results\`；用户跑 13:52:48–13:56:10 |
| **Archive/pinned/图标/Linux 静态 audit** | **PASS 24/24**（10 items；pinned；无 R23；C+3 `98d3fd81…`/C+2 `88ff6f05…` 未动；无 Release/tags；release.yml 停用；图标；Linux tar/deb/rpm/install.sh 静态；provenance；R22 post-pin 回填） | `verify-c4-audit-2026-12-24.{md,json}` |
| **Linux clean VM**（QEMU TCG；Ubuntu 24.04.5；phase1 在线 staging → phase2 `-nic none` 离线） | **43 PASS / 0 FAIL / 1 NOTE**：tar 安装/卸载/零残留/用户文件保留/二次卸载幂等；deb 安装/卸载/零残留/SBOM 两路径一致；doctor 0/0；manifest/SBOM/SPDX/MITNC/LICENSE；`install.sh` + **C+4 sums（tar/deb/install）**；`lanc new hello`；rpm 未原生/离线（NOTE/ENV）；E03 build 环境 NOTE | `verify-c4-linux-2026-12-24.{md,json}`；raw `Man大文件\c4-linux-results\`（5 文件+SHA）；`verify-c4-linux-phase1-stage.txt`、`-phase2-serial-extract.txt`、`-run.log.txt` |
| **IR-43 独立复现** | **C1/C2/C3 rc=0（接受）= UNSOUND_FN；L1 rc=1 E-BORROW-CONFLICT（正确拒）；A1–A4/B1 对照符合**；rustc 1.100.1：C1–C3 **E0506**、L1 **E0499+E0506**；用 C+4 pinned portable `bin/lanc.exe`（sha `377eba05…`；commit `7539ff37`）；**未用** `target/debug/lanc.exe`（17:33、`commit unknown` = R23 WIP） | `verify-ir43-repro-2026-12-24.{md,json}`；`scripts/verify-ir43-repro.ps1`；`scripts/verify-ir43-cases/`（9 探针） |
| **R22 CI / 回填** | run `51517506048` **success** + 回填 `fee5bfc9`（post-pin docs-only；4 job 全绿；仅 ci；release 未触发）；archive pin 时 pending 标记保留、**不重打**；R20 HOLD；R23 不入 C+4 | `verify-c4-audit`、`verify-c4-p20b`、`verify-release-readiness-2026-12-24-c3` |
| **29FI / readiness（C+4 独立口径）** | C+4 29FI **28/1/0/0**（B04 fixed-build C+4 PASS；E03 PARTIAL；非 29/29；**C+3 旧 B04 PARTIAL 保留**；C+3 29FI 28/1 保留）；readiness c3 **4/24** 保持；C+4 独立 **4/24**（证据口径；**因 IR-43 P0 不可验收/release-ready**） | `verify-c4-29fi-readiness-2026-12-24.{md,json}`；`verify-29fi-execution-plan-2026-12-24.*`；`verify-release-readiness-2026-12-24-c3.*` |

## 3. D176 / IR-43 影响与最终状态

- **IR-43 [P0] OPEN**：条件多候选 `vec_push` + 重借用 → 写被借候选基被接受（C1–C3 unsound FN；rustc E0506；L1 正确拒）；R22 代码；C+4 含 → **C+4 不可验收 / 非 release-ready / 不可关闭**；**final DEFERRED**；**不重打 C+4**；**R23 授权为修复轮（不进 C+4）**；**P0 不 waiver**；不发布；L2；待 R23 修复 + independent 复核 + Lead/用户决定是否新候选（C+5）。
- **v29**：44 发现 / CLOSED_BY_REVIEW 27 / CWL 1 / FIXED 4 / PARTIAL 4 / OPEN 8（P0 4：IR-01/02/03/**IR-43**；P1 0；P2 4：IR-28/29/35/38；IR-44 CLOSED_BY_REVIEW）；R23 WIP 进行中（verify 未触碰/未提交）。
- **未完成/待**：C+4 最终验收（deferred；R23 修复/用户 C+5 决定）；independent/Lead 对 C+4 证据/final 的复核；rpm 原生/离线（NOTE/ENV）；E03 build PARTIAL；F-02/F-03、IR-28/29/35/38、IR-01/02/03、IR-43 仍 OPEN；R20 HOLD；C+3 冻结/C+2 只读；发布冻结。
- **不代签/不写 C+4 已验收/已通过/已关闭/已发布**；不重打 C+4/C+3/C+2；不改核心/R23 WIP；不抢全量门/锁；P0 不 waiver；L2。
- 边界：VM/TCG/单次/phase1 在线 staging；Windows P20b 为 elevated admin、B silent；Linux rpm 未原生；图标为程序化断言（无 GUI 截图）；物理/真机/arm64/air-gap 未做；不写 C+4 release-ready。
