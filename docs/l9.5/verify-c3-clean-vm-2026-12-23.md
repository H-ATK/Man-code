# C+3 / E4 clean VM 复测（交付 10 项：E4 tar + 交付 `install.sh`；离线；19/19 PASS）

> 角色：并行 AI-2 `verify-release`（task-14）。依据 D114/D115/D116/D117：**C+3 候选/release head = E4 `9b504a935b7b12dfb8260fbba82ce7a59e1523e8d29595639352f2fa1a4263c2`**；**E3 作废**；**D116 本地重打**（归档 `Man大文件\candidate-c3-9b504a93`；非 GHA、未上传 dev-latest；`run_id=local`）。
> **本复测严格使用 C+3 交付面**：**E4 tar**（`man-lang-0.1.0-linux-x86_64-full.tar.gz`，sha256 `dc6e629c…`；manifest.commit=**E4**；**tar 不含 install.sh**）+ **交付第 10 项 `install.sh`**（sha256 **`38645def…`**=E4=`28cecbb6`=verify 19/19 快照）；C+2 E2 tar（`b5d58f0d…`）仅作回滚/损坏基线；旧 installer `bd6cdfae…`（E2）仅作 ENOSPC 半装基线。
> 证据：本文件 + `verify-c3-clean-vm-2026-12-23.json`（19 检查）+ `verify-c3-clean-vm-2026-12-23-raw.txt` + `verify-c3-clean-vm-2026-12-23-run.sh`。**C+2 保留缺陷候选**；B5 不入；不写 29/29、F-04 全过、C+2/C+3 release-ready、发布；P0 不 waiver；L2。

## 1. 环境/口径

- **VM**：Ubuntu 24.04.5 cloud image（`noble-server-cloudimg-amd64.img`；607,831,552 B）；QEMU TCG `-cpu max -smp 2 -m 4G`；overlay 12G fresh；phase1 在线仅 staging（E4 tar/C+2 tar/交付 install.sh/旧 installer；**不改 payload**）→ poweroff；**phase2 `-nic none` 离线**；串口 root；VM（非物理）。
- **两 hash（记录）**：E4 tar sha256 **`dc6e629c6a46c828c917a589582ed1376df92363c080bd37597cb2e5af870354`**（174,092,736 B）；交付 install.sh sha256 **`38645def84d79e5476d32696fb871fb8a3419ebc6a94e2e71ed9c2cd2fb382a1`**（33,373 B）；E4 tar manifest.commit=**`9b504a93…`**；**tar 内 installer 条目数=0**。
- **判定**：19 项（A 有效 fresh；B 损坏 incoming/旧包拒绝+旧安装完整+有效 C+2↔C+3 升级回滚；C fresh 损坏无半装；D 真 220MB ENOSPC 无半装+旧安装器半装基线+plain 拒绝+`--uninstall --force`/`--clean-partial`；E corrupt manifest/非 root/`--modify-path`/零残留）；`verify-c3-clean-vm-2026-12-23.json` 为机器可读结果。

## 2. 结果（19/19 PASS；raw 逐项可复核）

| # | 场景 | 实测（raw） | 结果 |
|---|---|---|---|
| A1/A2 | 有效 E4 fresh（交付 install.sh）；身份/健康 | `A_INSTALL_RC=0`（payload/post-install 输出）；state YES/YES/YES；**E4 `9b504a93…`**+LLVM 23.1.7；doctor 0/0 | PASS |
| B1 | C+3 上 `--force` 损坏 C+2（bin/lanc 0B） | rc1 拒绝；仍 E4；doctor 0/0；state 全 YES | PASS |
| B2 | 有效 C+2 `--force`（回滚） | rc0；`be292d70…`；doctor 0/0 | PASS |
| B3 | C+2 上 `--force` 损坏 C+2 | rc1；仍 C+2；doctor 0/0 | PASS |
| B4 | C+2 上 `--force` 损坏 C+3（E4 tar 0B lanc） | rc1；仍 C+2；doctor 0/0 | PASS |
| B5 | 有效 C+2→C+3 `--force` | rc0；**E4**；doctor 0/0；user-keep 两处保留 | PASS |
| B6 | `--uninstall` | rc0；state NO/NO/NO；prefix 仅 `user-keep.txt`；root 用户文件保留 | PASS |
| C1 | fresh 损坏 C+3（0B lanc） | rc1；NO/NO/NO；prefix 空 | PASS |
| C2 | fresh 损坏 README | rc1；NO/NO/NO；prefix 空 | PASS |
| C3 | fresh 有效 C+3 + uninstall | rc0；E4；doctor 0/0；uninstall rc0；零残留 | PASS |
| D1 | **真 220MB loop ENOSPC fresh**（E4 tar+交付 installer） | rc1；`No space left…`；`cleanup: partial fresh install removed (user files kept)`；NO/NO/NO；prefix 空；loop 仅 lost+found | PASS |
| D2 | 旧 installer 基线（220MB ENOSPC） | rc1；半装 `lib/man=YES manifest=NO`；`bin,lib` | PASS（基线复现） |
| D3 | 半装 plain `--uninstall` | rc1 拒绝+指引（`--uninstall --force`/`--clean-partial`）；半装保持 | PASS |
| D4 | 半装 `--uninstall --force`；**用户文件（loop 写满前放置）** | rc0；forced cleanup；NO/NO/NO；prefix 空；**`D4_USER_KEEP=keep-me`** | PASS |
| D5 | 半装 `--clean-partial` | rc0；NO/NO/NO；prefix 空 | PASS |
| E1 | 损坏 manifest 后 `--uninstall` | rc1 拒绝；state YES/YES/YES（不删） | PASS |
| E2 | 非 root 安装 /opt | rc1；无安装 | PASS |
| E3 | `--modify-path` 安装/卸载 | rc0；marker 1→0；E4；卸载 rc0；NO/NO/NO；prefix 空 | PASS |

- **D4 改进闭环**：C+2 复测时 loop 写满导致 `user-keep` 无法写入（未验证该场景用户文件保留）；本轮在 old installer 写满**前**放置 `/opt/small/user-keep.txt` → `--uninstall --force` 后 `keep-me` 保留 → **该限制在 C+3/E4 clean VM 已闭环**。
- **tar/installer 分离**：`C3_TAR_INSTALLER_ENTRIES=0`；交付 install.sh 独立安装成功（`38645def…`）；tar 内 15 files manifest.commit=E4；符合 D114（tar 不变、installer 第 10 项、clean VM 用交付 installer 资产）。

## 3. 判定

- **C+3/E4 clean VM（E4 tar + 交付 install.sh）19/19 PASS**：E4 fresh/doctor；FI-FIND-01（损坏 incoming/old 拒绝、旧安装完整、不静默损坏、有效 C+2↔C+3 升级回滚）；FI-FIND-02（真 220MB ENOSPC 自动清理无半装、旧半装基线、plain 拒绝、`--uninstall --force`/`--clean-partial` 清理、user-keep 保留）；corrupt manifest/非 root 拒绝；`--modify-path` 成对；零残留。
- **不写**：C+3 release-ready/已发布/IR-31/32 已闭合/F-04 全过/29/29；P0 不 waiver；L2。

## 4. 限制（如实；P11 必列）

- VM/QEMU TCG（非物理）；离线；OS Ubuntu 24.04.5；**交付面 = D116 本地重打归档**（无 GHA run；`run_id=local`；E4 CI 另证）；Windows clean VM FI 批次 Lead/用户。
- FI-FIND-01 回滚恢复树损坏负例未在真 tar 注入（repair fixtures 覆盖）；ENOSPC 用 220MB loop；未覆盖真断电/其他配额路径（Linux 后期硬中断另见 `verify-f02-late-stage-interruption`，限定）。
- 旧 installer 基线 `bd6cdfae…`（C+2 E2）；C+2 tar 仅作回滚/损坏基线；C+2 保留缺陷候选。
- 不写 29/29、F-04 全过、F-03 关闭、C+2/C+3 release-ready、发布；P0 不 waiver；L2。
