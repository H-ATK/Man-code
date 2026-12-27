# task-154（夜间续 ③）：**Rocky 9.9 clean VM（strict air-gap）— 52 PASS / 10 FAIL / 3 NOTE**：安装/rpm/回滚通过；**LLVM 23.1.7 需 GLIBC_2.38，Rocky 9.9 glibc 2.34 → doctor/LLVM 10 项失败 = GL-01 兼容缺口**

> 角色：verify-release（task-154；D395）。**VM/TCG 单跑；非物理；不称 clean/Gate-L；不关 Gate；无付费；B13 非 B9；GAP-35 OPEN。**
> **结论（如实，未过）**：**Rocky Linux 9.9（Blue Onyx；glibc 2.34）clean VM** 在 **严格 air-gap**（两阶段 `-nic none`；vvfat 分盘 `/dev/vdb1`+`/dev/vdc1`；cidata ISO seed）下：**52 PASS / 10 FAIL / 3 NOTE**。**tar 安装、版本 commit、host target、`--check`、`new`、卸载/幂等、rpm 安装/卸载、用户文件保留、D180 回滚、残留 5/5 均通过**；**10 项失败全部源于捆绑 LLVM 23.1.7 需要 `GLIBC_2.38`/`2.36`，Rocky 9.9 只有 glibc 2.34**：`/lib64/libc.so.6: version 'GLIBC_2.38' not found`（ld.lld/clang）→ `lanc --version` 显示 `LLVM 未找到`、doctor **D4 [FAIL] E-DOCTOR-LLVM**、D5/D6 失败 → B4–B6/C4–C6/D9–D10/D15–D16 失败。**= GL-01 真实兼容缺口（Rocky/RHEL 9 不支持当前 LLVM 捆绑；需旧 glibc LLVM 构建/最低 glibc 文档/单独 RHEL9 工具链）；不是 lanc 代码缺陷（CLI/安装正常）。** **不称 Rocky 9 通过。**

## 1. 运行

- 镜像 `Rocky-9-GenericCloud-Base-9.9-20261112.0.x86_64.qcow2`；OS **Rocky Linux 9.9 (Blue Onyx)** kernel 5.14.0-741.22.1.el9_9.x86_64；QEMU TCG `-cpu max -m 4096 -smp 2`；fresh overlay。
- Phase1（strict air-gap，no NIC）：`ASSETS_SOURCE=local-disk`；`ASSET_DEV=/dev/vdb1` + `/dev/vdc1`；`SHA_CHECK_RC=0`；extract OK；marker True。Phase2（no NIC；`NET ifaces: lo`）离线执行。
- 尝试如实：首轮 Rocky HTTP-staging 尝试在 cloud-init/stage 启动后卡住（`NET_UP` 后无 `DL_OK`，约 8min；杀掉自己的 qemu；**不计入**）；改用 strict air-gap 方案后完整跑完（上方结果）。

## 2. 结果（52 PASS / 10 FAIL / 3 NOTE）

| 组 | 结果 | 说明 |
|---|---|---|
| A 资产 | 5/5 | sha 全符 |
| B tar | 通过：B1–B3、B7–B19；**B4/B5/B6 FAIL** | install / version commit a000dd5f / host target / `--check` / `new` / uninstall / 用户文件 / 幂等 OK；**`LLVM 未找到`；doctor D4 [FAIL] E-DOCTOR-LLVM**；`--run` clang 失败（GLIBC_2.38/2.36；NOTE/ENV） |
| C rpm | 通过：C1–C3、C7–C15；**C4/C5/C6 FAIL** | `rpm -ivh` 成功；`/usr/bin/lanc --version` commit 对；rpm/sbom/manifest/remove/用户文件/残留 OK；**LLVM/doctor 同因失败** |
| D D180 回滚 | 通过：D1–D8、D11–D14、D17–D19；**D9/D10/D15/D16 FAIL** | 旧 C4→当前→回滚旧→卸载链路 OK；**doctor（升级后/回滚后）因 LLVM 缺失失败** |
| E 残留 | 5/5 | 无 bin/lanc、/usr/local/bin/lanc、/usr/bin/lanc、/etc/profile.d/man.sh；仅用户文件 |
| NOTE（3） | — | `--run` ENV（clang GLIBC_2.38）；deb 未测（无 dpkg）；air-gap 文案（沿用 Fedora 旧 NOTE；实际严格） |

- **根因证据**：`DOC: [FAIL] D4 (E-DOCTOR-LLVM) 找不到 llvm-as`；`D5 ld.lld .../ld.lld: /lib64/libc.so.6: version 'GLIBC_2.38' not found`；`D6 clang ... version 'GLIBC_2.38' not found`；`RUN: clang 失败`（libstdc++ 需 GLIBC_2.36/2.38）。
- **影响/建议（报 Lead）**：①GL-01 的 Linux 支持矩阵应写清 **minimum glibc / 发行版**（Ubuntu 24.04 glibc 2.39 ✓、Fedora 43 2.42 ✓、Rocky 9.9 2.34 ✗）；②修复选项：用较旧 glibc 兼容的 LLVM 23.1.7 构建（或静态链接/自带 glibc 的 clang）、或声明只支持 glibc ≥2.38（Rocky 10+/Ubuntu 24.04+）；③Rocky 10 未跑（可能 glibc 2.39 可过 — 待测）；④不把 Rocky 9 写为通过/clean。

## 3. 残余

1. **Rocky 9：未通过（52/10/3）** — GL-01 兼容缺口（LLVM glibc 要求）；未修复；报 Lead。
2. Rocky 10 未跑；Debian 12 镜像占位 ENV/USER；Ubuntu/Rocky air-gap 本轮未做（Fedora 43 + Rocky 9 已 air-gap；Ubuntu 仅 HTTP staging deb）。
3. VM/TCG 单跑；非物理；非 Windows clean VM；**不称 clean/GL-01/GL-10/Gate-L/1.0**；GAP-35 OPEN；无付费。
4. seed 内嵌 offline 文案沿用 Fedora 版（NOTE 文案 stale；实际隔离以 `-nic none`/lo/本地资产为准）。

## 4. 证据

- 本报告 + `verify-task-154-rocky9-airgap-clean-vm-2026-12-27.json`；归档 `Man大文件\task-154-clean-vm-followups-2026-12-27\rocky9-airgap\`（phase1/phase2/run 日志、脚本、SHA256SUMS）。
- 脚本：`scripts\verify-t143-rocky-airgap-clean-vm.ps1`（airgap harness 换 Rocky 镜像）；`verify-t143-*` 既有 airgap 脚本；镜像/资产同前。
- 关联：`verify-task-154-ubuntu-deb-clean-vm-*`（32/0/2）；`verify-task-154-airgap-clean-vm-*`（Fedora 62/0/3）；`verify-task-154-gl-matrix-delta-2026-12-27.md`。
