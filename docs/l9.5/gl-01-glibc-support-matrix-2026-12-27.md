# GL-01 Linux glibc 支持边界 / 支持矩阵（D398 临时边界，待用户确认；2026-12-27；**GL-01 未关闭；GL-10 未过；Gate-L NOT_PASSED**）

> 角色：并行 AI-1 `docs-delivery`（**task-158**；docs-only；Lead D398；`[skip ci]`；无付费；不发布；不实现/不改代码/CI/门）。输入：verify **task-154 `93519bdf`**（D398 验收）：Ubuntu 24.04 clean VM deb 32/0/2 PASS；Fedora 43 strict air-gap 62/0/3 PASS；Rocky 9.9 strict air-gap **52 PASS/10 FAIL/3 NOTE 未通过**（捆绑 LLVM 23.1.7 需 `GLIBC_2.38`/2.36，Rocky 9.9 glibc 2.34 → `E-DOCTOR-LLVM`）；**非 lanc 代码缺陷**；安装/rpm/回滚通过。
> **性质**：**记录 Lead D398 临时边界（待用户确认）**，不是最终支持承诺、不是 1.0 发布支持声明；**不关闭 GL-01/GL-10/Gate-L**；不发布；不把 Rocky 9 写为通过；不把旧证据改写/删除；**task-160 independent 将复审该判定是否过度/缺口**。
> **结论先行**：**GL-01 仍未关闭；GL-10 未过；Gate-L NOT_PASSED；1.0 未完成；不发布**。D398 临时边界：**当前二进制最低 glibc ≥2.38**（LLVM 23.1.7 捆绑）；**Rocky 9.9/RHEL 9 不支持当前 LLVM 捆绑**；**Ubuntu 24.04、Fedora 43 通过**；**Rocky 10 未测（D398）**；Debian 12 镜像占位；**不给 Rocky 9 通过**；旧 glibc LLVM 独立工具链=后续可选任务/不现在做。

## 1. Lead D398 临时边界（2026-12-27；待用户确认）

| 项 | 边界（D398；待用户确认） | 证据/备注 |
|---|---|---|
| 当前二进制最低 glibc | **≥2.38**（LLVM 23.1.7 捆绑的 glibc 要求；`GLIBC_2.38`/2.36） | task-154 Rocky 9.9 实证：lld/clang `version 'GLIBC_2.38' not found`；**待独立核**：旧 IR-30/README 曾记 `lanc` 需 ≥2.39、bundled LLVM ≥2.38/2.36（见 §4 待统一） |
| Rocky 9.9 / RHEL 9 | **不支持当前 LLVM 捆绑**（glibc 2.34） | Rocky 9.9：52 PASS / 10 FAIL / 3 NOTE（未通过）；安装/rpm/回滚通过；10 项失败全因 LLVM glibc；**非 lanc 代码缺陷** |
| Ubuntu 24.04 | **通过**（glibc 2.39） | clean VM deb：**32 PASS / 0 FAIL / 2 NOTE**（task-154；`dpkg -i`→doctor 0/0→`--check`→`dpkg -r`→残留） |
| Fedora 43 | **通过**（glibc 2.42） | **strict air-gap** clean VM：**62 PASS / 0 FAIL / 3 NOTE**（两阶段 `-nic none`；vvfat 本地盘；cidata ISO） |
| Rocky 10 | **未测（D398；task-154 未跑）** | **旧 F-04（2026-12-23）曾有 Rocky 10.3 clean VM 33/0/1 PASS / FI-B07 dnf PASS**；与 D398 时点/口径不同 → **待 task-160/Lead 统一**（§4）；不把旧证据当当前 bundle 已验，也不删旧记录 |
| Debian 12 | **镜像占位（ENV/USER）** | deb 已在 Ubuntu 24.04（Debian 系）验；Debian 12-specific 未跑 |
| 旧 glibc LLVM 独立工具链 | **后续可选任务；不现在做** | 若用户需 Rocky 9/RHEL 9：旧 glibc 兼容 LLVM 构建/静态/自带 clang/单独工具链（D398 明确后置） |
| Rocky 9 通过？ | **不通过、不称 clean** | 52/10/3；未修复；报 Lead；**不给 Rocky9 通过** |
| GL-01 / GL-10 / Gate-L | **未关闭/未过** | 本边界不改变门状态；不发布；无付费 |

## 2. 支持矩阵（Linux；截至 task-154/D398；非发布支持声明）

| 发行版/环境 | glibc | 结果（task-154） | 说明/缺口 | 证据 |
|---|---|---|---|---|
| **Ubuntu 24.04.5 LTS**（x86_64，clean VM） | 2.39 | **PASS — deb 32/0/2** | `dpkg -i`（deb `ab9a7eb3…`）→ `/usr/bin/lanc` a000dd5f+LLVM 23.1.7 → doctor 0/0 → sbom MITNC → manifest current → `--check` PASS → `dpkg -r` → 移除/用户文件保留/dpkg absent；tar 快查 8/8、残留 3/3；**Debian 12-specific 仍 ENV/USER**；apt-get 路径未测 | `verify-task-154-ubuntu-deb-clean-vm-2026-12-27.{md,json}` |
| **Fedora 43**（x86_64，clean VM；strict air-gap） | 2.42 | **PASS — 62/0/3** | phase1+phase2 `-nic none`（仅 lo）；vvfat 分盘 `/dev/vdb1`+`/dev/vdc1`；cidata ISO seed；tar 19+rpm 15+D180 回滚 19+残留 5 全过；**严格 air-gap 仅 Fedora 达成**（Ubuntu/Rocky air-gap 未做） | `verify-task-154-airgap-clean-vm-2026-12-27.{md,json}`；`verify-task-143-fedora-clean-vm-*` |
| **Rocky Linux 9.9**（x86_64，clean VM；strict air-gap） | 2.34 | **FAIL — 52 PASS / 10 FAIL / 3 NOTE（未通过）** | 失败 B4–B6/C4–C6/D9–D10/D15–D16：捆绑 LLVM 23.1.7 需 `GLIBC_2.38`/2.36（`/lib64/libc.so.6: version 'GLIBC_2.38' not found` → lld/clang → doctor `E-DOCTOR-LLVM`、`LLVM 未找到`）；**安装/rpm/回滚/残留通过**；**非 lanc 代码缺陷**；不称干净/通过 | `verify-task-154-rocky9-airgap-clean-vm-2026-12-27.{md,json}` |
| Rocky 10 | — | **未测（D398）** | 旧 F-04：Rocky 10.3 33/0/1 PASS（2026-12-23；`f04-closure-with-limitations-2026-12-23.md`；`c67acac3`）；D398 未纳入当前 bundle 复测 → 待统一 | D398；旧 F-04/P9/P10（历史） |
| Debian 12 | — | **ENV/USER（镜像占位）** | 28KB 占位镜像；需用户镜像；Ubuntu deb 已补 Debian 系一票，不等于 Debian 12 已验 | task-154 Ubuntu report NOTE |
| Ubuntu/Rocky air-gap | — | **未做** | 仅 Fedora 43 strict air-gap；Ubuntu 为 HTTP staging（phase2 `-nic none`）；Rocky 9 为 strict air-gap | task-154 delta |
| Windows clean VM / 物理 / arm64 | — | 不在本矩阵（未变） | 不受 D398 影响；不称 clean/Gate-L/1.0 | 既有记录 |

## 3. 失败细节与归因（Rocky 9.9；如实）

- **结果**：**52 PASS / 10 FAIL / 3 NOTE**。**通过**：A 资产 5/5；tar 安装/version commit/host target/`--check`/`new`/uninstall/用户文件/幂等；rpm 安装/卸载/用户文件/残留；D180 回滚链路（旧 C4→当前→回滚旧→卸载）；残留 5/5。**失败（10）**：B4/B5/B6、C4/C5/C6、D9/D10/D15/D16。
- **根因（非 lanc 代码缺陷）**：`DOC: [FAIL] D4 (E-DOCTOR-LLVM) 找不到 llvm-as`；`D5 ld.lld ... /lib64/libc.so.6: version 'GLIBC_2.38' not found`；`D6 clang ... version 'GLIBC_2.38' not found`；`--run` clang 失败（libstdc++ 需 GLIBC_2.36/2.38）→ `lanc --version` 显示 `LLVM 未找到`、doctor D4 E-DOCTOR-LLVM、D5/D6 失败。**安装/rpm/回滚正常** → **兼容缺口（LLVM 捆绑的 glibc 要求）**，不是安装器/lanc CLI 代码缺陷。
- **未做/不宣称**：不称 Rocky 9 clean/通过；不称 GL-01/GL-10/Gate-L/1.0 通过；不把 `--run` 的 NOTE 写成通过；未修复；未新开 IR/P0；旧 glibc LLVM 工具链未做（D398：后续可选）。

## 4. 待统一/缺口（交 task-160 independent；不隐藏、不删旧证据）

1. **Rocky 10 口径**：D398 写“**Rocky 10 未测**”（task-154 未跑）；旧 **D109/IR-30/F-04（2026-12-23）** 记录 **Rocky 10.3 clean VM 33/0/1 PASS**（`f04-closure-with-limitations-2026-12-23.md`；P9/P10 FI-B07 dnf PASS；`c67acac3`），root README 旧文写“RHEL/Rocky 10+ 支持”。→ **时点/资产/commit 不同；不得把旧证据当当前 bundle 已验，也不得删除旧记录**；请 Lead/independent 明确：是“task-154 未测”还是“当前二进制不支持 Rocky 10”；若沿用旧 10.3 证据需注明时点/资产/是否需复测。
2. **最低 glibc 口径**：D398 写“**当前二进制最低 glibc ≥2.38**（LLVM 23.1.7 捆绑）”；旧 IR-30/README 写“`lanc` 需 glibc ≥2.39；bundled LLVM/libstdc++ 需 2.38/2.36”。task-154 Rocky 9.9 观察到 **`lanc --version`/安装/rpm 通过**而 LLVM/clang/ld.lld 因 `GLIBC_2.38` 失败（**lanc 自身最低 glibc 需独立核**：readelf/objdump；本线未跑构建/未核 ELF）→ 请 independent 以实测核对“≥2.38”是否充分/过度，以及旧“lanc ≥2.39”是否仍成立。**本文件按 D398 记录，不自行改判**。
3. **Debian 12**：镜像 28KB 占位；deb 只在 Ubuntu 24.04 验；Debian 12-specific（apt/dpkg 版本）仍 ENV/USER。
4. **air-gap**：仅 Fedora 43 严格达成；Ubuntu/Rocky air-gap 未做；vvfat FAT16 需拆分/换介质；不称通用。
5. **arm64/物理/Windows**：未变；不称 clean/Gate-L/1.0。
6. **门/状态**：**GL-01 未关闭；GL-10 未过；Gate-L NOT_PASSED；1.0 未完成；不发布**；GAP-35 OPEN；无付费；未关 Gate；task-160 复审。

## 5. 证据索引

- `docs/l9.5/verify-task-154-ubuntu-deb-clean-vm-2026-12-27.{md,json}`（Ubuntu 24.04 deb 32/0/2）。
- `docs/l9.5/verify-task-154-airgap-clean-vm-2026-12-27.{md,json}`（Fedora 43 strict air-gap 62/0/3）。
- `docs/l9.5/verify-task-154-rocky9-airgap-clean-vm-2026-12-27.{md,json}`（Rocky 9.9 52/10/3；glibc 2.34；E-DOCTOR-LLVM）。
- `docs/l9.5/verify-task-154-gl-matrix-delta-2026-12-27.md`（GL-09/10/11d 增量；不重写全表）。
- 历史（不删）：`docs/l9.5/f04-closure-with-limitations-2026-12-23.md`（Rocky 10.3 33/0/1；F-04 带限制）；`docs/l9.5/verify-task-143-fedora-clean-vm-2026-12-27.*`；`docs/l9.5/verify-task-120-linux-clean-vm-2026-12-27.*`。
- 决策：`设计文档/19` §5.222 D398（task-154 验收 + 临时边界）；`README.md` 平台支持边界（task-158 同步）；`设计文档/18` §10 历史注（task-158）。
- 本文件：`docs/l9.5/gl-01-glibc-support-matrix-2026-12-27.md`。
