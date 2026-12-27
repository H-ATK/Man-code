# task-168：GL-01 / GL-10 矩阵增量（D398 证据补充；**不关闭/不称 clean；D398 仍待用户**）

> 角色：verify-release（task-168）。增量于 `verify-task-143-gl-09-10-11d-gap-matrix-2026-12-27.*` 与 `verify-task-154-gl-matrix-delta-2026-12-27.md`。**Gate-L NOT_PASSED；1.0 未完成；GL-01 未关；GL-10 未过；不称 clean；无付费；B13 非 B9。**
> **新增（当前终稿 bundle = build `a000dd5f`；代码=`5697b1ba`）**：**Rocky 10.3 clean VM strict air-gap：62 PASS / 0 FAIL / 3 NOTE；完整工具链通过**（LLVM 23.1.7 / doctor 0/0 / `--check`；tar/rpm/D180 回滚/sbom/卸载/残留）。

## 更新行（GL-01 Linux 发行版/工具链边界；GL-10 安装/更新/回滚/clean VM）

| 发行版（当前 bundle；clean VM） | 结果 | 说明 |
|---|---|---|
| Ubuntu 24.04 | ✓ deb 32/0/2（task-154）；tar 快查 8/8 | 完整工具链通过；deb-on-Ubuntu 已验 |
| Fedora 43 | ✓ strict air-gap 62/0/3（task-154） | 完整工具链通过；rpm/回滚/残留全过 |
| **Rocky 10.3（Red Quartz）** | **✓ strict air-gap 62/0/3（task-168；本次）** | **完整工具链通过**（LLVM 23.1.7/doctor 0/0/`--check`）；tar+rpm+D180 回滚+sbom+卸载+残留；`--run` ENV（host crt/gcc）；deb 未测（无 dpkg） |
| Rocky 9.9 | ✗ 52/10/3（task-154） | glibc 2.34；LLVM 23.1.7 需 GLIBC_2.38/2.36 → LLVM/doctor 10 项失败（E-DOCTOR-LLVM）；lanc/安装/rpm/回滚可运行；**完整工具链不支持/整体不通过** |
| Debian 12 | ENV/USER | 镜像 28KB 占位；未验 |
| Windows clean VM/UAC | ENV/USER | 未验（用户项） |
| arm64 | ENV | 未验 |

- **D398 证据补充**：Rocky 10.3 当前 bundle 完整工具链可用（本次）；Ubuntu 24.04/Fedora 43 通过；Rocky 9.9 仅 lac/安装/rpm/回滚，完整工具链不支持；**最低 glibc 边界（≥2.38）/是否旧 glibc LLVM 仍待用户决定（D398）**。
- **旧 F-04 Rocky 10.3 33/0/1 旧证据不当当前已验**；本次为当前终稿 bundle 独立 clean VM 复测。
- **GL-01**：仍未关（D398 待用户；Debian 12/Windows/arm64/物理等缺；GL-10 未过）。
- **GL-10**：clean VM 覆盖 +Rocky 10.3（strict air-gap）；仍缺 Debian 12、Windows clean VM/UAC、arm64、物理；**不称 clean**；GAP-35 OPEN；外部审计待。
- **GL-09/GL-11d**：无变化（不重写；见 143 矩阵）；GL-07 CLOSED F1；GL-05/06 0/2；Gate-L NOT_PASSED。
- **air-gap**：Fedora 43 / Rocky 9.9 / **Rocky 10.3** 已 strict air-gap；**Ubuntu strict air-gap 仍未做**。
