# task-168：**Rocky 10.3 clean VM（当前终稿 bundle；strict air-gap）— 62 PASS / 0 FAIL / 3 NOTE**：完整工具链通过（LLVM 23.1.7 / doctor 0/0）；D398 证据补充；**不关 GL-01/GL-10/Gate-L；不称 clean；D398 仍待用户**

> 角色：verify-release（task-168；D398 证据补充）。**VM/TCG 单跑；非物理；不称 clean/Gate-L；不关 GL-01/GL-10；无付费；B13 非 B9。**
> **结论**：**Rocky Linux 10.3（Red Quartz；kernel 6.12.0-264.16.1.el10_3）clean VM**，使用**当前终稿 bundle**（构建 `a000dd5f`；代码= `5697b1ba`；tar `f22a7617…`/rpm `d4ade356…`/deb `ab9a7eb3…`/install `062cb85b…`/旧 C4 `3482de67…`），**strict air-gap**（两阶段 `-nic none`；vvfat 分盘 `/dev/vdb1`+`/dev/vdc1`；cidata ISO seed）下：**62 PASS / 0 FAIL / 3 NOTE**。**完整工具链通过**：`LLVM 23.1.7` 找到、**doctor 0 errors 0 warnings**（D4 llvm-as/D5 ld.lld/D6 clang 全 ok，**无 GLIBC_2.38 缺符号**）、`--check` PASS；**tar 安装/卸载、rpm 安装/卸载、D180 回滚、sbom MITNC、残留全部通过**。**对比 Rocky 9.9：52/10/3（glibc 2.34 缺 GLIBC_2.38 → LLVM/doctor 失败）**。**D398 证据补充**：Rocky 10.3 当前 bundle 通过完整工具链；**最低 glibc/是否旧 glibc LLVM 仍由用户决定（D398 待用户）**；**不关闭 GL-01/GL-10/Gate-L；不称 clean**。

## 1. 运行

- 资产：`Rocky-10-GenericCloud-Base-10.3-20261112.0.x86_64.qcow2`（542MB；存在且可用）；OS **Rocky Linux 10.3 (Red Quartz)** kernel 6.12.0-264.16.1.el10_3.x86_64；QEMU TCG `-cpu max -m 4096 -smp 2`；fresh overlay。
- **strict air-gap**：phase1 00:32:43–00:35:18（`-nic none`；`ASSET_DEV=/dev/vdb1`+`/dev/vdc1`；`ASSETS_SOURCE=local-disk`；`SHA_CHECK_RC=0`；marker True）；phase2 00:35:18–00:39:18（`-nic none`；`NET ifaces: lo`）。
- 结果：**`pass=62 fail=0 note=3`**（同 Fedora 43/Rocky 9 套件：A 资产 5；B tar 19；C rpm 15；D D180 回滚 19；E 残留 5；3 NOTE）。

## 2. 关键结果

| 项 | 结果 |
|---|---|
| tar | install.sh ok；version **a000dd5f + LLVM 23.1.7**；**doctor 0 errors 0 warnings**；`--check` PASS；new/uninstall/用户文件/幂等 |
| rpm | `rpm -ivh` ok；`/usr/bin/lanc --version` a000dd5f+LLVM；doctor 0/0；sbom MITNC；`rpm -e`；残留/用户文件保留 |
| D180 回滚 | 旧 C4（7539ff37）→ 当前 → 回滚旧 → 卸载 19/19；doctor 全程 0/0 |
| sbom/残留 | MITNC @ /usr/lib/man-lang；无 bin/lanc、lib/man、/usr/local/bin/lanc、/usr/bin/lanc、/etc/profile.d/man.sh；仅用户文件 |
| **完整工具链** | **PASS**：D4 llvm-as 23.1.7、D5 ld.lld 23.1.7、D6 clang 23.1.7 全 ok；无 GLIBC_2.38 missing |
| `--run` | **NOTE/ENV**：cloud image 缺 host crt/gcc 链接前置（rc=1；非产品失败；`--check` 独立 PASS） |
| `--check` | PASS |

- NOTE 3：`--run` ENV（host crt/gcc）；deb 未测（无 dpkg；Debian 12 占位）；air-gap 文案沿用 Fedora 旧 NOTE（**实际严格**：两阶段无 NIC/本地 vvfat/cidata seed）。
- glibc 版本未由脚本打印；Rocky 10.3 预期 ≥2.39，bundle LLVM/doctor/--version 全工作（无 GLIBC 缺符号）→ 完整工具链可用。

## 3. D398 / GL-01 / GL-10 更新（不关闭）

- **D398 证据补充（当前 bundle）**：Ubuntu 24.04 ✓（deb 32/0/2）；Fedora 43 ✓（strict air-gap 62/0/3）；**Rocky 10.3 ✓（本次；strict air-gap 62/0/3；完整工具链通过）**；Rocky 9.9 ✗（52/10/3；glibc 2.34 缺 GLIBC_2.38 → 仅 lanc/安装/rpm/回滚可运行，完整工具链不支持）。
- **仍待用户**：最低 glibc 边界（≥2.38 口径）/是否提供旧 glibc LLVM 构建（D398 待用户）；**不关闭 GL-01/GL-10/Gate-L**；**不称 clean**。
- 旧 F-04 Rocky 10.3 33/0/1 旧证据**不当当前已验**；本次为当前终稿 bundle 的独立 clean VM 复测（记录见 `verify-task-168-gl-01-gl-10-matrix-delta-2026-12-28.md`）。

## 4. 残余

1. `--run` ENV（host crt/gcc）；`--check` PASS；deb 未测（无 dpkg）；glibc 具体版本未打印（行为证据=LLVM/doctor 通过）。
2. VM/TCG 单跑；非物理；非 Windows；Ubuntu strict air-gap 仍未做（Rocky 10/Rocky 9/Fedora 已做）。
3. 旧 F-04 证据历史化；**D398 仍待用户**；**GL-01/GL-10 未关；Gate-L NOT_PASSED；1.0 未完成；不称 clean**；B13 非 B9；无付费；不关 Gate/不代签/不称安全。

## 5. 证据

本报告 + `verify-task-168-rocky10-clean-vm-2026-12-28.json`；`verify-task-168-gl-01-gl-10-matrix-delta-2026-12-28.md`；归档 `Man大文件\task-168-rocky10-clean-vm-2026-12-28\`（phase1/phase2/run 日志、脚本、SHA256SUMS）。脚本：`scripts\verify-task-168-rocky10-airgap-clean-vm.ps1`（复用 air-gap harness + Rocky 10.3 镜像）。关联：`verify-task-154-*`（Rocky 9.9 / Ubuntu deb / Fedora strict air-gap）；`verify-task-143-*`。
