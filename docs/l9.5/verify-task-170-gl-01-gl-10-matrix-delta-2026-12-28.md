# task-170：GL-01 / GL-10 矩阵增量（Ubuntu strict air-gap 未完成/ENV；Debian 12 ENV）— **不关闭；不称 clean；D398 待用户**

> 角色：verify-release（task-170；11:54 恢复）。增量于 `verify-task-168-gl-01-gl-10-matrix-delta-2026-12-28.md` 与 task-143/154 矩阵。**Gate-L NOT_PASSED；1.0 未完成；GL-01 未关；GL-10 未过；不称 clean；无付费；B13 非 B9。**

| 项（当前 bundle a000dd5f；clean VM） | 状态 | 说明 |
|---|---|---|
| Fedora 43 strict air-gap | ✓ 62/0/3（task-154） | 完整工具链通过 |
| Rocky 10.3 strict air-gap | ✓ 62/0/3（task-168） | 完整工具链通过（LLVM 23.1.7/doctor 0/0） |
| Rocky 9.9 strict air-gap | ✗ 52/10/3（task-154） | glibc 2.34 → 完整工具链不支持；仅 lanc/安装/rpm/回滚 |
| Ubuntu 24.04 非 air-gap deb clean VM | ✓ 32/0/2（task-154） | 完整工具链通过；deb 安装/卸载/残留 |
| **Ubuntu 24.04 strict air-gap** | **未完成 / ENV（task-170 本次）** | phase1 通过（marker/SHA rc0/local-disk/no NIC）；phase2 no-net cloud-init 卡住无结果；attempt2 26/6/2 为 seed 占位符误报（产品项 PASS，不计正式 PASS）；**缺口保留** |
| **Debian 12** | **ENV / USER** | `debian-12-genericcloud-amd64.qcow2` 28,672B 占位；未跑 deb；不伪造 |
| Windows clean VM/UAC | ENV / USER | 未验 |
| arm64 | ENV | 未验 |
| 物理机/UEFI 真机等 | 未验/缺口 | 不称 clean |

- **GL-01**：仍未关（D398 最低 glibc 边界待用户；Ubuntu strict air-gap/Debian 12/Windows/arm64/物理等缺口；GL-10 未过）。
- **GL-10**：clean VM 覆盖 +Fedora 43/Rocky 10.3 strict air-gap + Ubuntu 非 air-gap deb；**Ubuntu strict air-gap 未取得 PASS（ENV）**；Debian 12 ENV；**不称 clean**；GAP-35 OPEN；外部审计待。
- **air-gap**：Fedora 43 / Rocky 9.9 / Rocky 10.3 已 strict air-gap；**Ubuntu 24.04 strict air-gap 缺口仍在**（本次尝试 phase1 通过、phase2 cloud-init 卡住；两次 harness bug：①vvfat 覆盖 run-offline ②seed 占位符未替换）。
- **D398**：待用户；不改边界口径；**不关 GL-01/GL-10/Gate-L；不称 clean**。
