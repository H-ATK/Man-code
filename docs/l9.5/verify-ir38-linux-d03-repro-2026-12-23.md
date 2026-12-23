# IR-38 Linux/C+3 clean VM D03 复现（损坏已装 `install-manifest.json` 后 version/doctor/--uninstall/升级/强制重装）——2026-12-23 20:3x

> 角色：并行 AI-2 `verify-release`（task-14）。触发：P13（`f8811bdb`）将 Windows D03 观察记为 **IR-38 [P2] OPEN**，并建议 "verify 在 Linux/C+3 clean VM 复现（损坏 install-manifest.json 后 `--version`/`doctor`/`--uninstall`/升级行为）"。本文件 = **Linux 侧复现证据**；**IR-38 仍 OPEN**（检测/恢复 UX；非 P0/P1；不阻断 C+3 冻结/FI 闭合）；不写全过/发布；P0 不 waiver；L2。
> 证据：本文件 + `verify-ir38-linux-d03-repro-2026-12-23.json` + `verify-ir38-linux-d03-repro-2026-12-23-raw.txt` + `verify-ir38-linux-d03-repro-2026-12-23-run.sh`；Windows 对侧 `winfi-c3-windows-2026-12-23.*`；P13 `independent-review-p13-c3-freeze-winfi-2026-12-23.md`。

## 1. 方法/环境

- **VM**：clean Ubuntu 24.04.5 cloud image（`noble-server-cloudimg-amd64.img`；QEMU TCG `-cpu max -smp 2 -m 4G`；overlay 12G fresh）；phase1 在线 staging（E4 tar + 交付 `install.sh` + C+2 tar/旧 installer；`payload` 不改）→ poweroff；**phase2 `-nic none` 离线**；串口 root；VM（非物理）。
- **资产**：**C+3/E4 tar**（`dc6e629c…`；manifest.commit=E4；不含 installer）+ **交付 `install.sh`**（`38645def…`）；C+2 pkg（`b5d58f0d…`）+ 旧 installer（`bd6cdfae…`）作升级/回滚对照。
- **脚本**：`verify-ir38-linux-d03-repro-2026-12-23-run.sh`（安装 → 记录 manifest sha/size → 破坏 manifest → `--version`/`doctor` → plain `--uninstall` → C+2 旧 installer `--force` → E4 `--force` → uninstall → 再次损坏+`--force` 重装；每步记录 rc/state）。
- **说明**：首轮（20:31–20:33）因 harness 未把交付 `install.sh` 复制进 `pkg-c3` 导致安装 rc2（无效，已弃用；修 harness 后重跑）；**权威 = 第二轮（20:34–20:38；raw 如上）**。

## 2. 结果（Linux/C+3；raw 逐项）

| 步骤 | 实测 | 判定 |
|---|---|---|
| A 有效 E4 fresh（交付 install.sh） | `A_INSTALL_RC=0`（`payload validation: 15 files verified`）；version=E4+LLVM 23.1.7；`doctor` rc0/0 errors/0 warnings；manifest 原 sha `88fe631a…`、2847B | 基线正常 |
| B 损坏已装 `install-manifest.json`（写 32B 坏 JSON；sha `537d1956…`） | **`--version` rc0**（正常 E4 输出）；**`doctor` rc0 / `0 errors, 0 warnings`；`MANIFEST_WORDS=0`（未告警/未检出）** | **检测缺口与 Windows 一致（跨平台）** |
| C plain `--uninstall` | **rc1**：`error: /opt/man-d03/lib/man/install-manifest.json is corrupt or not a Man install manifest; refusing to guess or delete anything. Remove manually: /opt/man-d03/lib/man and /opt/man-d03/bin`；state 保持 YES/YES/YES（bin/lib/manifest 在；未删） | **fail-closed 安全；需人工清理** |
| D 有效 C+2 旧 installer `--force`（升级/回滚） | **rc1**，同错误（refuse；state 保持；version 仍 E4；doctor 0/0） | **升级/回滚被阻塞** |
| E 有效 E4 `--force`（重装） | **rc1**，同错误（state 保持；version E4；doctor 0/0） | **重装被阻塞** |
| F `--uninstall`（再次） | rc1；state 保持 | 同上 |
| G/H 再次安装/损坏+`--force` 重装 | `G_INSTALL_RC=1`、`H_CORRUPT_FORCE_REINSTALL_RC=1`；state 保持；version E4；doctor 0/0 | 仍 fail-closed |
| I `--uninstall` | rc1；`STATE bin/lanc=YES lib/man=YES manifest=YES`；`LEFT=bin,lib,` | 最终未删/无半删 |

- **结论（Linux/C+3）**：①**`--version`/`doctor` 对损坏的已装 `install-manifest.json` 不告警/不检出**（doctor 0/0）——与 Windows D03 相同 → **IR-38 跨平台确认（诊断/完整性检出缺口）**；②**安装器操作（plain uninstall / C+2 `--force` 升级 / E4 `--force` 重装）全部 fail-closed rc1**（`refusing to guess or delete anything`；提示人工删除路径）；**无静默删除/无半删/无静默错值**；③**恢复被阻塞**：用户须按错误提示手工 `rm -rf /opt/man-d03/lib/man /opt/man-d03/bin` 后重装（或恢复原 manifest），升级/重装/卸载在损坏 manifest 下均不可用；④与 Windows 对侧差异：Windows Inno 卸载**安全可用**（exit0/零残留/PATH 菜单恢复；不依赖该 manifest），Linux 侧则 fail-closed 阻断——**两平台都安全（不丢失/不半删），但检测与恢复 UX 需改进**。
- **判定/建议（供 IR-38 闭环/owner）**：**IR-38 [P2] OPEN**（维持；非 P0/P1）：①`doctor`/`--version` 对损坏 `install-manifest.json` 告警/报错（建议诊断码/可行动提示）；②安装器错误提示保持可行动（已给路径）；可考虑 `--repair-manifest`/`--clean-partial` 类似恢复；③文档/限制记录两平台差异（Linux fail-closed 阻断 vs Windows Inno 卸载可用）；不改 C+3 冻结/FI 闭合/发布冻结（D124–D126）；**不写全过/发布**。

## 3. 关联/状态

- **IR-38**：Windows D03 观察（P13）→ 本 Linux/C+3 复现 → **跨平台确认**；**仍 OPEN**（检测/恢复 UX；非 P0/P1）；P13+本证据供 P14/owner 决定修复与闭环；**不阻断 C+3 冻结（D119/D120）**、P11 FI 闭合、发布冻结（D124–D126）。
- **29FI**：FI-D03 已 EXECUTED_VERIFY（Windows 安全卸载 + 观察；Linux 拒绝+恢复；本复现为补充证据；IR-38 记入）；**29FI = 22/7/0/0**（非 29/29）；P0 不 waiver。
- **发布/冻结**：**D119 C+3 内部冻结候选**；**D124/D125/D126：不上传 GitHub Release（dev-latest/pre-release/正式/Assets）；其他 GitHub 正常；release.yml Release 上传已停（主线 `56b9f52b`）；内部包仅本地；正式发布待 1.0 全清单+全部门+全测试/验收+用户同意**；C+3 非 release-ready/未发布；P0 不 waiver；L2。
