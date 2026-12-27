# task-154：GL-09/10/11d 矩阵增量（22:5x–23:1x）— Ubuntu deb 32/0/2；严格 air-gap 62/0/3；Rocky 9 待

> 增量于 `verify-task-143-gl-09-10-11d-gap-matrix-2026-12-27.*`（不重写全表；**不称 clean/Gate-L/1.0**；Gate-L NOT_PASSED；GL-07 CLOSED F1；GL-05/06 0/2；GAP-35 OPEN；B13 非 B9；无付费）。
> **新证据（task-154）**：①**Ubuntu 24.04 clean VM deb 安装/使用/卸载/残留 32 PASS / 0 FAIL / 2 NOTE**（`verify-task-154-ubuntu-deb-clean-vm-*`）；②**Fedora 43 严格 air-gap clean VM 62 PASS / 0 FAIL / 3 NOTE**（无 NIC 两阶段；拆分 vvfat 本地盘 `/dev/vdb1`+`/dev/vdc1`；cidata ISO seed；`verify-task-154-airgap-clean-vm-*`）；③**Rocky 9.9 clean VM（strict air-gap）：52 PASS / 10 FAIL / 3 NOTE** — **未通过**：安装/rpm/回滚/残留通过；**bundled LLVM 23.1.7 需 GLIBC_2.38，Rocky 9.9 glibc 2.34 → LLVM/doctor 10 项失败（E-DOCTOR-LLVM）** = **GL-01 兼容缺口**（`verify-task-154-rocky9-airgap-clean-vm-*`）。

## 变化行（GL-10 / GL-01 安装与 clean VM；air-gap）

| 判据/项 | 之前（task-143） | task-154 后 |
|---|---|---|
| **deb-on-clean-VM** | 未装（Fedora 无 dpkg；Debian 镜像 28KB 占位）→ 缺口 | **Ubuntu 24.04 clean VM：dpkg -i / deb 使用 / dpkg -r / 残留 32/0/2 PASS**；**Debian 12-specific 仍 ENV/USER**（镜像占位）；apt-get 路径未测 |
| **air-gap** | 未达成（vvfat FAT16 516MB<621MB；回退宿主 HTTP + phase2 离线） | **Fedora 43 严格 air-gap 达成：phase1+phase2 均 `-nic none`（仅 lo）；资产本地 vvfat 分盘（456MB+165MB → /dev/vdb1 /dev/vdc1）；seed cidata ISO；`ASSETS_SOURCE=local-disk`；SHA rc0；62/0/3 PASS**；Ubuntu/Rocky air-gap 未做；vvfat FAT16 限制→需拆分/换介质 |
| **clean VM 覆盖** | Ubuntu（task-120；tar/rollback）；Fedora 43（task-143；tar/rpm/rollback；HTTP staging） | **+Ubuntu 24.04 deb（32/0/2）**；**+Fedora 43 strict air-gap（62/0/3）**；Ubuntu air-gap 未做；Rocky 9 待（尝试中）；**Debian 12 ENV/USER（占位镜像）**；Windows clean VM ENV/USER；arm64 缺 |
| **dpkg/rpm** | rpm 原生通过（Fedora） | **rpm 原生（Fedora；含 strict air-gap 重跑）**；**deb 原生（Ubuntu 24.04 dpkg；32/0/2）**；Debian 12 未测；apt-get 未测；arm64 未测 |
| **D180 回滚** | Fedora（C4→当前→回滚 19/19） | 不变（strict air-gap 再跑 19/19；Ubuntu tar 快查 8/8 未含回滚） |
| **严格 air-gap 定义证据** | — | 无 NIC（NET ifaces=lo；phase1/phase2 均 -nic none）；无宿主 HTTP（ASSETS_SOURCE=local-disk）；无网络 seed（cidata ISO）；日志归档 |

| **Rocky 9.9（glibc 2.34；strict air-gap）** | — | **52 PASS / 10 FAIL / 3 NOTE（未通过）**：tar/rpm/D180 回滚/残留通过；**LLVM 23.1.7 需 GLIBC_2.38（Rocky 9.9 2.34）→ LLVM/doctor 10 项失败（E-DOCTOR-LLVM）** = **GL-01 兼容缺口**；需旧 glibc LLVM 构建/最低 glibc 文档/单独 RHEL9 工具链；Rocky 10 未测 |

## 仍缺（GL-09/10/11d 未变硬缺口）

1. P0 GAP-03/07/25 OPEN；GL-04a/GL-04c 未完成；B13 活跃（非 B9；clean 判定 Lead；无全量门不谈 clean）。
2. 物理 UEFI 真机 / Cortex-M/SBC / SMP/中断/DMA/IOMMU / 真实驱动/Pure → ENV/BLOCKED；EFI stub kernel 启动未实现（task-122；可行性已交）。
3. **Debian 12 clean VM ENV/USER**（镜像 28KB 占位）；**Rocky 9 未完成**；Ubuntu/Rocky air-gap 未做；arm64 缺；Windows clean VM/UAC ENV/USER。
4. 外部人工审计未做（Gate-L 级）；DAP flake 加固 task-153 由主线做（verify task-148 triage 已交；原 failure 保留）。
5. GL-05/06 0/2；GL-07 CLOSED F1；GL-09/GL-10/GL-11d 未过；Gate-L NOT_PASSED；1.0 未完成；不发布；无付费。

## 证据

`verify-task-154-ubuntu-deb-clean-vm-2026-12-27.*`；`verify-task-154-airgap-clean-vm-2026-12-27.*`；本增量；归档 `Man大文件\task-154-clean-vm-followups-2026-12-27\`。
