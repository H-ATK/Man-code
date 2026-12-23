# F-04 RHEL/Rocky clean VM（RHEL 兼容：Rocky 9.9 / Rocky 10.3；QEMU TCG；离线 `-nic none`；C+2 资产 E2）——**支持边界发现：RHEL/Rocky 10+ 支持；RHEL/Rocky 9 不支持（glibc 2.34）**（verify-release；2026-12-23）

> 角色：并行 AI-2 `verify-release`（task-14）。Lead 排期：RHEL/Rocky clean VM（Fedora 43 C 28/0 已有；RHEL/Rocky 仍缺；Rocky cloud image + QEMU TCG 离线；C+2 或 C 资产如实标）。结果：**Rocky 10.3（RHEL 10 等效）33 PASS / 0 FAIL / 1 NOTE**；**Rocky 9.9（RHEL 9 等效）不兼容**（真实兼容性发现：`lanc` 需 **GLIBC_2.39**；bundled LLVM 经 libstdc++ 需 **GLIBC_2.38/2.36**；Rocky 9 glibc 2.34）。**用户已接受该支持边界（RHEL/Rocky 10+ 支持、9 不支持并文档化）**；F-04/F-03/F-02 保持 OPEN（严格口径；不书面豁免）；C+2 冻结 E2、非 release-ready/未发布；不写通过。证据：本文件 + `verify-f04-rocky-rhel-clean-vm-2026-12-23.json` + `verify-f04-rocky10-clean-vm-raw-2026-12-23.txt` + `verify-f04-rocky9-clean-vm-raw-2026-12-23.txt` + `verify-f04-rocky9-clean-vm-diag-2026-12-23.txt` + `verify-f04-rocky-images-2026-12-23.txt`。

## 1. 镜像 / VM / 资产

- **镜像（官方 CHECKSUM 匹配）**：**Rocky 9.9** GenericCloud `Rocky-9-GenericCloud-Base-9.9-20261112.0.x86_64.qcow2`（**649,199,616 B**；sha256 `4f88f4209de50813d8054ab97309e7169a580206a0c4ea04f375d36c4846d50e` = official `...latest...CHECKSUM`）；**Rocky 10.3** GenericCloud `Rocky-10-GenericCloud-Base-10.3-20261112.0.x86_64.qcow2`（**568,000,512 B**；sha256 `68eae06d402c8b19e7dca06e85bdc43a3476089afa3ee20d93d0d43cf9871e9e` = official `...latest...CHECKSUM`）；NJU 镜像（文件）+ download.rockylinux.org（CHECKSUM）；`verify-f04-rocky-images-2026-12-23.txt`。
- **VM**：QEMU on Windows 11 宿主；**TCG `-cpu max -smp 2 -m 4G`**（无管理员/UAC/提权）；fresh overlay 12G（Rocky 10）；Rocky 9 overlay 经清理（首测受残留 rpmdb 污染，见 §3）；phase1 在线 staging（user-net；cloud-init NoCloud；从宿主 HTTP 取 C+2 资产；poweroff）；phase2 **离线 `-nic none`**（`NET ifaces: lo` only）；root 串口 shell 手动执行 `bash /opt/man-test/run-test.sh`；结束 `poweroff -f`；**VM（非物理/非 air-gap）**；guest root only。
- **OS**：Rocky 9.9（Blue Onyx；kernel 5.14.0-741.22.1.el9_9；**glibc 2.34**）；Rocky 10.3（Red Quartz；kernel 6.12.0-264.16.1.el10_3；glibc 2.39+）。
- **资产**：C+2 归档 `Man大文件\candidate-c2-be292d70`（E2 构建）：rpm 129,311,749B `d57859f5…`（`%{LICENSE}`=MITNC；30 路径含两 SBOM）；tar 174,039,594B `b5d58f0d…`；`install.sh` C+2 F2b 树；**非 C+1/C 资产**（C+2）。

## 2. Rocky 10.3（RHEL 10 等效）：**33 PASS / 0 FAIL / 1 NOTE**（`verify-f04-rocky10-clean-vm-raw-2026-12-23.txt`）

- **原生 rpm（C+2 rpm；Rocky 10 原生 rpm 4.16+ 环境）**：`rpm -qpl` exit0（**30 路径**）；含 `/usr/bin/lanc`、`sbom.spdx.json`；`%{LICENSE}`=**LicenseRef-MITNC-1.0**；**`rpm -ivh` exit0（native dep check）**；`rpm -q man-lang`；`rpm -V man-lang` payload verify；`/usr/bin/lanc --version`=**commit E2（be292d70…）+ LLVM 23.1.7**；`doctor` **0 errors, 0 warnings**；manifest commit=E2；**SBOM 两路径** `/usr/lib/man-lang/sbom.spdx.json` + `/usr/share/man-lang/sbom.spdx.json` 存在且**一致**、MITNC；LICENSE MITNC（NO CLAUDE）；`rpm -e man-lang` exit0；`/usr/bin/lanc`、`/usr/lib/man-lang` 清除；**用户文件保留**。
- **tar（C+2 tar + install.sh）**：install exit0；`--version` commit E2 + LLVM 23.1.7；doctor 0/0；SBOM 存在；`lanc new hello` exit0；uninstall exit0；`bin/lanc`、`lib/man` 清除；用户文件保留。
- **NOTE**：`lanc run hello` 未断言（QEMU TCG 下 bundled `ld.lld` segfault；环境限制；C+2 release linux-full/clean Win11 覆盖）。
- **结论**：**RHEL 10 等效（Rocky 10）clean VM 离线：原生 rpm + tar 安装/doctor/SBOM/卸载零残留 PASS**；**RHEL/Rocky 10+ 支持**（glibc 2.39+）。

## 3. Rocky 9.9（RHEL 9 等效）：**不支持（真实兼容性边界；非 C+2 失败掩码）**

- **运行时（`verify-f04-rocky9-clean-vm-diag-2026-12-23.txt`；清理 rpmdb 后）**：
  - `/usr/lib/man-lang/bin/lanc` → **`weak version 'GLIBC_2.39' not found`**（lanc 仍能打印 commit E2+`LLVM 未找到`）；`/usr/bin/lanc` 为 349B wrapper。
  - bundled `llvm-as`/`clang` → **`GLIBC_2.38` / `GLIBC_2.36 not found (required by bundled libstdc++.so.6)`** → LLVM 不可运行；`doctor` **1 errors**（D4）。
  - `lanc new hello` 可运行（脚手架）；tar install/uninstall 可完成；但 LLVM/doctor 不可用 → **C+2 Linux full 在 Rocky 9 不可用**。
  - rpm 侧：`rpm -qpl` 30 路径、`%{LICENSE}`=MITNC 正常；`rpm -ivh` 原生可安装（Rocky TCG 慢 ~7min）；`rpm -q` 安装成功；**`rpm -ivh` 首测失败系 overlay 残留 rpmdb 污染（"already installed" + 文件被清）**，清理后安装成功（非包缺陷；首测 16/18 FAIL raw 如实保留）。
- **静态 ELF（WSL `strings`；C+2 tar 解包）**：`bin/lanc` max **GLIBC_2.39**；`llvm-as` max GLIBC_2.34 + bundled libstdc++ 需 **GLIBC_2.38/2.36**；`clang`/`ld.lld` 同（GLIBCXX_3.4.30）→ **构建于 Ubuntu 24.04（glibc 2.39）** 的 C/C+1/C+2 Linux full 要求 **glibc ≥2.39（lanc）/≥2.38（LLVM libs）**；**RHEL 9/Rocky 9（glibc 2.34）不在支持范围**。
- **支持边界（用户已接受；文档化）**：**RHEL/Rocky 10+ 支持（glibc 2.39+；Rocky 10.3 实测 33/0）**；**RHEL/Rocky 9 不支持（glibc 2.34；实测不符 + 静态 ELF 双证）**。建议：文档/§18.8 写明最低 glibc 要求，或另在旧 glibc 基础（如 Rocky 9 构建机）构建；**不在本线改 dist/CI**；F-04/F-03/F-02 保持 OPEN；由 Lead/P8/用户定口径（不写通过）。

## 4. 状态

- **RHEL/Rocky 边界**：RHEL/Rocky 10+ 支持；9 不支持并文档化（用户已接受）；**真实兼容性发现**（非 C+2 缺陷掩码；C/C+1/C+2 同构建基础，均要求 glibc 2.39/2.38）。
- **F-04/F-03/F-02/H3/29 FI/P0 OPEN**（严格口径；F-04 关闭口径待 Lead/用户/P8 定；本文件不写关闭/通过）；F-01 CLOSED_BY_REVIEW（元数据）；IR-26/27/25 CLOSED_BY_REVIEW（P8）；IR-28 OPEN；IR-08 FIXED_AWAITING_REVIEW；C+2 冻结 E2、非 release-ready/未发布；C/C+1/C+2 归档不动；B5 不入；**暂停**（用户 14:05；不启动新任务；H3 8h/29 FI/F-04/F-03 最终关闭/F-02 新任务留待恢复）。
