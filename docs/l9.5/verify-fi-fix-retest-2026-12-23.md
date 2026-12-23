# FI-FIND-01/02 修复复测（clean Ubuntu VM；离线；repair-485 install.sh 快照）：19/19 PASS（2026-12-23 18:0x–18:11）

> **交付确认（18:1x，Lead）**：repair-485 已提交 **`28cecbb6`**；`28cecbb6:dist/linux/install.sh` sha256 = **`38645def84d79e5476d32696fb871fb8a3419ebc6a94e2e71ed9c2cd2fb382a1`**，与本复测快照完全一致 → **本 19/19 PASS 对应交付版本 `28cecbb6`**；Lead 决定推进 **C+3**（= C+2 E2 `be292d70` + repair-485 `28cecbb6`；不纳入 B5；C/C+1/C+2 归档保留）。C+3 待 E3 构建/审计/clean VM 复测/P11；仍不写 C+2/C+3 release-ready。
>
> 角色：并行 AI-2 `verify-release`（task-14）。触发：Lead 17:35 恢复指示——**FI-FIND-01（P0）/FI-FIND-02（P1）等 repair 交付→verify clean VM 复测（截断/0 字节 payload 拒绝、不静默损坏；ENOSPC 清理/可卸载；有效包回滚回归）→写 `verify-fi-fix-retest-*`**。repair-485 修复侧（`dist/linux/install.sh` + smokes + `docs/l6/repair-485-*`）已完成但**本轮复测时未提交/未交付**（工作树 WIP；等待 mainline gate/lock）——本复测对 **repair-485 工作树 `install.sh` 快照 `sha256 38645def…`** 独立在 clean VM 验证；**交付后已确认 28cecbb6 的 install.sh hash 一致（38645def…）**，无需重跑；其他交付文件 hash 见 §4/交付记录。
> 证据：本文件 + `verify-fi-fix-retest-2026-12-23.json`（19 检查）+ `verify-fi-fix-retest-2026-12-23-raw.txt`（串口原始）+ `verify-fi-fix-retest-2026-12-23-run.sh`（VM 内脚本）。**C/C+1/C+2 归档与候选 worktree 未改**；C+2 仍含旧 `install.sh` → **非 release-ready/发布阻断；C+3 待 Lead/用户定**；**不写 29/29、F-04 全过、C+2 release-ready、F-02/F-03 关闭；P0 不 waiver；L2**。

## 1. 环境与口径

- **VM**：Ubuntu 24.04.5 cloud image（`noble-server-cloudimg-amd64.img`；607,831,552 B）；QEMU TCG `-cpu max -smp 2 -m 4G`；overlay 12G fresh；cloud-init phase1 在线仅 staging（C+2 tar / C+1 tar / install-new / install-old / run-retest；无 payload 改写）→ poweroff；**phase2 `-nic none` 离线**；串口 root；VM（非物理）。
- **资产**：C+2 归档 `Man大文件\candidate-c2-be292d70`（E2=`be292d70`）；C+1 归档 `candidate-c1-6881e9a3`（E=`6881e9a3`，仅升级/回滚基线）；**old installer** = `be292d70:dist/linux/install.sh`（`sha256 bd6cdfae…`；C+2 原装）；**new installer** = repair-485 工作树快照（`sha256 38645def84d79e54…`）；**未改任何归档/候选**。
- **判定方式**：19 项检查（A 正常；B FI-FIND-01 升级/回滚损坏包；C FI-FIND-01 fresh 损坏包；D FI-FIND-02 真 ENOSPC/半装清理；E 回归）；每项以 raw 中 RC/状态/版本/doctor/残留为准；`verify-fi-fix-retest-2026-12-23.json` 为机器可读结果。
- **P10 定稿口径**：FI-FIND-01 **P0/IR-31 OPEN**（阻断；不 waiver）；FI-FIND-02 **P1/IR-32 OPEN**（F-02/F-03；不 waiver）。

## 2. 结果矩阵（19/19 PASS；raw 逐项可复核）

| # | 场景 | 期望 | 实测（raw） | 结果 |
|---|---|---|---|---|
| A1 | 有效 C+2 fresh（新 installer） | rc0；payload validation/post-install 输出 | `A_INSTALL_RC=0`；payload/post-install 输出存在 | PASS |
| A2 | 安装身份/健康 | E2；doctor 0/0 | `be292d70…`；`0 errors, 0 warnings` | PASS |
| B1 | **FI-FIND-01**：C+2 上 `--force` **损坏 C+1**（bin/lanc 0B） | rc≠0 拒绝；旧安装完整、不静默损坏 | `B1_DAMAGED_C1_FORCE_RC=1`；version 仍 E2；doctor 0/0；state 全 YES | PASS |
| B2 | 有效 C+1 `--force`（回滚/切换） | rc0；C+1；doctor 0/0 | `RC=0`；`6881e9a3…`；0/0 | PASS |
| B3 | C+1 上 `--force` 损坏 C+1 | rc≠0；仍 C+1 | `RC=1`；仍 `6881e9a3…`；0/0 | PASS |
| B4 | C+1 上 `--force` 损坏 C+2（0B lanc） | rc≠0；仍 C+1 | `RC=1`；仍 `6881e9a3…`；0/0 | PASS |
| B5 | 有效 C+1→C+2 `--force` | rc0；E2；doctor 0/0；用户文件保留 | `RC=0`；E2；0/0；user-keep 两处保留 | PASS |
| B6 | `--uninstall` 零残留/用户文件 | rc0；bin/lanc、lib/man、manifest 无；用户文件保留 | `RC=0`；状态 NO/NO/NO；prefix 仅 `user-keep.txt`；root 用户文件保留 | PASS |
| C1 | **FI-FIND-01**：fresh 损坏 C+2（0B lanc） | rc≠0；无半装 | `RC=1`；状态 NO/NO/NO；prefix 空 | PASS |
| C2 | fresh 损坏 README | rc≠0；无半装 | `RC=1`；NO/NO/NO；prefix 空 | PASS |
| C3 | fresh 有效 C+2 + uninstall | rc0；E2；0/0；卸载零残留 | `RC=0`；E2；0/0；uninstall rc0；NO/NO/NO；prefix 空 | PASS |
| D1 | **FI-FIND-02**：真 220MB loop ENOSPC fresh | rc≠0；**自动清理 partial（无半装）** | `D1_NEW_ENOSPC_RC=1`；`cp: No space left…`；`install failed; cleaning up partial fresh install...`；`cleanup: partial fresh install removed (user files kept)`；状态 NO/NO/NO；prefix 空；loop 仅 lost+found | PASS |
| D2 | 旧安装器对照：220MB ENOSPC | 复现旧缺陷：留半装 | old installer rc1；状态 `lib/man=YES manifest=NO`；`bin,lib` | PASS（基线复现） |
| D3 | 半装上 plain `--uninstall` | 拒绝并指引（不猜删） | `RC=1`；`Refusing to guess paths. Re-run with --uninstall --force (or --clean-partial)…` | PASS |
| D4 | 半装上 `--uninstall --force` | rc0；清 lib/man+bin/lanc；prefix 清 | `RC=0`；`forced cleanup done: removed … (user files outside these paths kept)`；状态 NO/NO/NO；prefix 空 | PASS（用户文件保留见限制） |
| D5 | 半装上 `--clean-partial`（别名） | rc0；清半装 | `RC=0`；NO/NO/NO；prefix 空 | PASS |
| E1 | 损坏 install-manifest 后 `--uninstall` | 拒绝；不删任何东西 | `RC=1`；`corrupt or not a Man install manifest; refusing…`；状态仍 YES/YES/YES | PASS |
| E2 | 非 root 安装到 /opt | 拒绝；无安装 | `RC=1`；`cannot create /opt/man-nr`；状态 NO/NO/NO | PASS |
| E3 | `--modify-path` 安装/卸载 | marker 成对；零残留 | 安装 rc0、marker=1；卸载 rc0、marker=0；NO/NO/NO；prefix 空 | PASS |

## 3. 判定（对 P10 两 gap 的复测）

- **FI-FIND-01（P0/IR-31）复测 PASS（限定）**：损坏 incoming/old payload（0B `bin/lanc`；README 篡改）在升级/回滚/新装路径均 **fail-closed**（rc1、旧安装完整、不静默损坏、无半装）；有效包升级/回滚/卸载回归正常；post-install 校验/自检输出存在。**对应 P10 的 D01 场景**。
- **FI-FIND-02（P1/IR-32）复测 PASS（限定）**：**真 220MB loop ENOSPC** 下 fresh 安装 **自动清理 partial、无半装**；旧安装器复现半装；半装 plain `--uninstall` 拒绝并给出 `--uninstall --force`/`--clean-partial` 指引；两者均 rc0 清理 `lib/man`+`bin/lanc`；损坏 manifest 仍拒绝；非 root 拒绝；`--modify-path` 成对；零残留。**对应 P10 的 B08 场景**。
- **不写**：C+2 release-ready / C+3 已定 / F-02/F-03 关闭 / 29/29 / F-04 全过；**P0 不 waiver；L2**。修复侧 485 的 WSL 22/0 仅作参考；**本文件为 clean VM 独立复测**。
- **下一步（owner）**：repair 提交/交付确认 hash（若 ≠`38645def…` 需复核/重跑）→ independent/Lead 复核 IR-31/IR-32 → **C+3 决策/重建**（Lead/用户；C+3 = C+2 + 修复 install.sh + smokes/docs；重打资产/审计/provenance）→ verify/independent **P11**；F-02/F-03 仍看 F-02 余项/H3/29 FI/P0/IR-22/29/33/签核。

## 4. 限制/如实

- **VM/QEMU TCG（非物理）**；**new installer 为 repair-485 工作树快照（未交付/未提交时复测）**；`old installer` 取自 E2（C+2 原装）。
- **FI-FIND-01 回滚恢复树损坏负例**未在真 tar 注入（repair fixtures 覆盖）；本轮覆盖损坏 incoming/old payload 拒绝、有效包升级/回滚/卸载。
- **FI-FIND-02**：真 ENOSPC 用 220MB loop；**D4 用户文件保留未验证**——旧安装把 loop 写满后 `echo keep-me > /opt/small/user-keep.txt` 失败（`No space left on device`，`D4_USER_KEEP` 空）→ 该场景用户文件保留由 repair fixture E 覆盖；本轮只确认强制清理仅移除 `lib/man`+`bin/lanc`（prefix 内）且不报错；未验证真断电/其他配额路径。
- C+2 未改；本复测不产生 C+3；**不把 repair-485 WSL 结果当 clean VM 结果**（本文件独立 VM）；不把通过写成 C+2 release-ready/P0 waiver/F-04 全过；L2。
