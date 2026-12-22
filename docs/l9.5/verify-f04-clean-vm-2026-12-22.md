# F-04 候选 C（`b1d569b8`）clean Linux VM（Ubuntu 24.04 cloud image；QEMU TCG；离线 `-nic none`）安装/升级/回滚/卸载验证 + VM 限制（verify-release）

> 角色：并行 AI-2 `verify-release`（task-14）。Lead/用户夜间授权（22:5x）：云镜像下载批准；F-04 clean Linux VM 在 C 上做安装/升级/回滚/离线；**不做管理员/UAC/提权**（相关项留明早）；VM 标 VM、WSL 非 clean OS、`-nic none` 仅 VM 离线、真机/物理仍 ENV_BLOCKED；不写通过；不改 CI/核心/dist/归档；C 固定 `b1d569b8`（F-03/F-04 用归档 `Man大文件\candidate-C-b1d569b8`）；B5 不入 C。
> 证据：本文件 + `verify-f04-clean-vm-2026-12-22.json` + `verify-f04-clean-vm-tcg-offline-serial-2026-12-22.txt`（T CG 离线测试原始串口输出）+ `verify-f04-cloud-image-2026-12-22.txt`。关联：`verify-f03-candidate-c-full-audit-2026-12-22.*`、`verify-candidate-c-tree-equiv-attestation-2026-12-22.*`、`docs/l6/repair-481-*`（repair task-20，Linux SBOM，post-C/C+1 待定）。

## 1. 镜像与清洁 VM

- **镜像**：Ubuntu 24.04.5 LTS **noble-server-cloudimg-amd64.img**（官方 cloud image；下载至 `Man大文件\f04-cloud`，不入库）；**607,831,552 B**；sha256 **`8b30889c4dd7210ebb9a875fb57ea0a678064afcbeea2c73fc921352dacf8757`** = TUNA 镜像 `SHA256SUMS` 对应行（`verify-f04-cloud-image-2026-12-22.txt`）；qcow2 3.5GiB virtual / 580MiB；经 TUNA 8 段并行 range 下载（22:51–22:52）。
- **VM**：QEMU（Windows 11 宿主；`qemu-system-x86_64`）；**fresh qcow2 overlay（12G；backing=云镜像；cloud-init growpart → `/dev/vda1` 11G）**；cloud-init NoCloud 无网络启动阶段仅用于**注入测试脚本 + 下载 C 资产 + 安装 rpm/cpio 工具（apt 走 TUNA）**；测试阶段**以 `-nic none` 重启（`NET ifaces: lo`；隔离）**，全部 C 资产为本地 `/opt/man-test/`（C 归档同字节）。
- **C 资产**：`Man大文件\candidate-C-b1d569b8`：C tar（174,031,668B `802addbf…`）、C deb（172,845,354B `9eeb81ae…`）、C rpm（129,310,021B `e4415cf1…`）；**测试夹具**（非候选资产）：B=0.1.1 tar（C tar 载荷 + manifest/mans.toml 版本元数据改 0.1.1，安装器/二进制仍 C）；B-broken（B 去 `bin/lanc`，用于失败回滚注入）。
- **测试触发**：VM 串口 root shell 内执行 `bash /opt/man-test/run-offline.sh`（离线阶段由 root 触发；自动 systemd 服务在早期运行中出现串口输出捕获异常，未作为证据；脚本结束 `poweroff -f`）。**未使用任何管理员/UAC/提权**（宿主非管理员；VM root 仅客户机内）。

## 2. 关键环境限制（**非 C 资产缺陷**；必须如实）

1. **WHPX 运行**：产物在 WHPX 客机（QEMU WHPX；guest flags 仅 `bmi1 avx2 bmi2`，缺 `avx/fma`）中 bundled `llvm-as` 报 **Illegal instruction (rc=132)** → `lanc --version` 显示 "LLVM 未找到"、doctor D4 失败、hello link 失败。C tar 内确有 `llvm-as`（7,350,616B，随 lib 复制成功）；**属 WHPX 客机 CPU 特性暴露限制，非 C 缺陷**（同包在 C 的 GHA Linux runner 与 WSL 主机 CPU 上 LLVM 23.1.7 / doctor 0/0）。
2. **TCG 运行**：`-accel tcg -cpu max`（smp 2/1）与 `-cpu Haswell` 下：`llvm-as`/`clang` 可运行，但 **bundled `ld.lld --version` 直接 Segmentation fault（rc=139）**（TCG 仿真限制；smp=1 仍复现）→ **`lanc run hello` 的链接步骤失败**（`clang: error: linker command failed`）。**属 QEMU TCG 对 lld 的仿真限制，非 C 缺陷**（同 C 资产：GHA release run `51068716346` linux-full 包内 doctor 0/0 + hello 通过；WSL 主机 CPU 上 repair 475 hello 通过；deb/rpm CI clean-env hello 通过）。
3. **结论**：本机 QEMU VM（WHPX/TCG）**无法完整运行 bundled `ld.lld`** → clean VM 的 **hello 链接/运行**不能作为 C 的完整证据（记为 **VM 环境阻塞/PARTIAL**）；其余安装/升级/回滚/卸载/deb/rpm 路径可验。真实 x86-64（AVX/FMA）主机/GHA runner 的 hello 证据见 CI/repair（非本 VM）。

## 3. TCG 离线测试结果（`verify-f04-clean-vm-tcg-offline-serial-2026-12-22.txt`；`pass=41 fail=12`）

- 环境：`host=man-c-vm kernel=6.8.0-155-generic`；`NET ifaces: lo`；`ISOLATION: -nic none`；资产本地。
- **通过（41）**：
  - **A. tar（C b1d569b8）**：`install.sh --prefix /opt/man-c` exit 0；`--version` = `lanc 0.1.0 (commit b1d569b8…)` + **LLVM 23.1.7**；`doctor` **0 errors, 0 warnings**；`lanc new hello` exit 0。**（hello `lanc run` 失败见 §2；非安装/doctor 问题）**
  - **B. 升级/回滚（夹具）**：A→B(0.1.1) `--force` exit 0、manifest 0.1.1；B→A 回滚 exit 0、manifest 0.1.0；**B-broken 失败注入**：`--force` 非零退出（rc=1），**自动回滚** → A 可运行、manifest=0.1.0、用户文件保留。
  - **C. 卸载**：`--uninstall` exit 0；`bin/lanc`、`lib/man` 清除；**用户文件保留**；二次卸载 exit 0（幂等）。
  - **D. deb（C）**：`dpkg -i` exit 0；`/usr/bin/lanc --version` commit C + LLVM 23.1.7；`doctor` 0/0；`dpkg -r` exit 0；`/usr/bin/lanc`、`/usr/lib/man-lang` 清除；用户文件保留。
  - **E. rpm（C）**：`rpm --root /opt/rpmroot --initdb`；`rpm --root -i --nodeps --nosignature --noscripts` exit 0；`rpm --root -q man-lang` OK；`/opt/rpmroot/usr/lib/man-lang/bin/lanc` 存在；`rpm --root -e` exit 0；payload 清除。
- **失败（12）**：
  - `lanc run hello` exit 1（**ld.lld segfault（TCG）**；非 C 缺陷；见 §2）。
  - rpm **载荷抽取**组 11 项：`rpm2cpio` exit 1 → `rpm.cpio` 空 → 后续 payload 解包/`--version`/`doctor`/LICENSE/manifest 断言全 FAIL（**工具链/VM 侧问题，不是 rpm 包断言失败**）。`rpm --root` 安装/查询/卸载 7 项已 PASS；`rpm -qpl` 可列出 payload（`/usr/bin/lanc`、`/usr/lib/man-lang/{LICENSE,README.md,bin/lanc,lib/man/llvm/bin/{clang,ld.lld,llvm-as,llvm-dwarfdump,llvm-objcopy},lib/man/llvm/lib/{libgcc_s.so.1,libstdc++.so.6,libz.so.1},man-env.sh,…}`，在 TCG 会话观察）。**rpm 载荷内容直接运行/doctor 的补测见 §4；不行则留明早/WSL。**

## 4. rpm 载荷核对（F-02 余项；`rpm --root` 已过；载荷抽取工具限制）

- 已确认（clean VM、离线）：`rpm --root -i/-q/-e` 通过，payload 安装与清除正确（§3 E）；`rpm -qpl` 列出 payload：`/usr/bin/lanc`、`/usr/lib/man-lang/{LICENSE,README.md,bin/lanc,man-env.sh,lib/man/llvm/bin/{clang,ld.lld,llvm-as,llvm-dwarfdump,llvm-objcopy},lib/man/llvm/lib/{libgcc_s.so.1,libstdc++.so.6,libz.so.1},…}`。
- **rpm2cpio 失败原因**（已取到 `rpm2cpio.err`）：Ubuntu 24.04 `rpm` 4.18 的 `rpm2cpio` 输出 `files over 4GB not supported by cpio, use rpm2archive instead`（exit 1）→ `rpm.cpio` 为空 → 载荷解包组 11 项断言失败。**属 Ubuntu rpm2cpio 工具限制**（`rpm --root` 用 librpm 解包正常；CI run `51068716346` linux-full step 12 在 GHA runner 上做过 rpm payload 提取 + clean-env doctor/hello + `rpm --root` 安装/查询/卸载并通过）；**不是 rpm 包内容断言失败**。
- **载荷内容直接运行/doctor（clean VM）**：TCG VM 会话未完成（rpm2cpio 工具限制/时间）；**clean VM 内 payload 直接运行仍为 gap**；`rpm --root` 安装/查询/卸载已在 clean VM 本地验证；payload 语义/doctor/hello 证据为 CI step 12（间接）+ provenance digest。
- **WSL 补测（非 clean OS；Lead 授权装 rpm）**：WSL Ubuntu 26.04.1 + **rpm 6.0.1**；C rpm：`rpm -qpl` 28 路径、`%{LICENSE}`=LicenseRef-MITNC-1.0、`rpm --root -i` rc=0、payload `--version`=commit C+LLVM 23.1.7、`doctor` **0/0**、LICENSE MITNC、manifest commit=C/llvm 23.1.7/files=14/has_sbom=false、**无 sbom.spdx.json**、`--root -q`/`-e` rc=0 零残留 → **payload 直接运行/doctor 在 WSL 本地已验证**；clean VM 的 rpm2cpio 限制仍为环境/工具项；详见 `verify-f02-rpm-payload-wsl-2026-12-22.{md,json}` + raw；C+1 复审用同法（WSL rpm --root + `rpm -qpl`/`%{LICENSE}`）。
- **WSL** 未用于本轮 clean-VM 结论（非 clean OS）；未安装 WSL rpm（时间/非必要）。
- **F-02 rpm 口径**：clean VM 已本地验 `rpm --root` 安装/查询/卸载（F-02 本地 rpm gap 缩小）；payload 直接运行仍 gap；整体 F-02 不自行关闭（Lead/independent）。

## 5. F-04 状态（不写通过）

| 项 | 状态 | 说明 |
|---|---|---|
| clean Linux VM 安装 tar/doctor/new | **PASS（VM；离线；TCG；41 项）** | clean Ubuntu 24.04 cloud VM；`-nic none`；C 资产；非物理机 |
| clean Linux VM 升级/回滚（夹具）/失败回滚/卸载零残留 | **PASS（VM；离线）** | A↔B fixture；broken-B 自动回滚；二次卸载幂等 |
| clean Linux VM deb 安装/doctor/卸载 | **PASS（VM；离线）** | C deb；用户文件保留、零残留 |
| clean Linux VM rpm `--root` 安装/查询/卸载 | **PASS（VM；离线）** | `rpm --root` 本地验证；clean VM 内 payload 直接运行受 rpm2cpio >4GB 工具限制（CI step 12 间接）；**WSL rpm 6.0.1 补测 payload --version/doctor 0/0/LICENSE/manifest（非 clean OS）** → `verify-f02-rpm-payload-wsl-2026-12-22.*` |
| clean Linux VM hello 构建/运行 | **PARTIAL/环境阻塞** | QEMU WHPX（缺 AVX/FMA→llvm-as SIGILL）与 TCG（ld.lld segfault）限制；非 C 缺陷；真实 CPU/GHA 证据另见 CI |
| clean VM 离线（`-nic none`） | **PASS（VM；仅 lo）** | 仅 VM 离线；非物理 air-gap |
| 交互式 UAC / Windows 安装 / Windows 升级回滚 | **待 ISO/明早** | Windows LTSC 2024 Eval ISO 下载中（Lead 维护；5.11GB；无管理员/UAC/提权，不申请不绕过）；GHA clean-runner 脚本化 C 证据已有（step 9/10） |
| 持久 clean Windows VM | **ENV_BLOCKED** | 需 ISO/许可/管理员；不伪造/不下载盗版；留明早用户 |
| Fedora/RHEL、Windows arm64、Linux arm64、物理机/真机、物理 air-gap | **未做/ENV_BLOCKED** | 不在本轮范围/无环境；真机仍 ENV_BLOCKED |
| 缺陷报告 | **无已证实 C 缺陷** | 本轮 VM 失败均为 hypervisor/工具链限制（WHPX ISA、TCG lld、rpm2cpio/工具）；如后续证实真实缺陷 → 只读取证报 Lead（不自行改 dist/CI/核心；修复由 Lead 派 repair；C 固定，C+1 由 Lead 决定） |

## 7. 12 FAIL 逐项归因（Lead 决策：产品/资产缺陷 0 项；环境/工具限制 12 项；C 不受影响）

| # | FAIL 断言 | 归因 | 依据/备注 |
|---|---|---|---|
| 1 | `lanc run hello` exit 1（`clang: error: linker command failed`） | **环境（QEMU CPU 仿真）** | TCG：bundled `ld.lld --version` Segfault(139)（smp1/2、`-cpu max`/Haswell 均复现）；WHPX：bundled `llvm-as` SIGILL(132)（guest 仅 `bmi1 avx2 bmi2`，缺 `avx/fma`）；非 C 资产缺陷：C GHA run 51068716346 linux-full 包内 doctor 0/0+hello 通过、deb clean-env hello 通过；WSL 主机 CPU repair 475 hello 通过 |
| 2 | `rpm2cpio exit0` FAIL(1) | **工具（Ubuntu 24.04 rpm 4.18 的 rpm2cpio）** | `rpm2cpio.err` = `files over 4GB not supported by cpio, use rpm2archive instead`；`rpm --root` 安装/查询/卸载正常；`rpm -qpl` 正常；CI step 12 有 rpm payload 提取+clean-env doctor/hello+`rpm --root`（GHA runner 通过） |
| 3 | `cpio extract rpm payload` FAIL(2) | **工具（同上连带）** | `rpm.cpio` 为空（#2 连带）；非 rpm 包内容断言 |
| 4 | `rpm payload lanc --version` FAIL(127) | **工具（同上连带）** | payload 未解包；CI step 12 + provenance digest 为间接证据 |
| 5 | `rpm payload commit C` FAIL(1) | **工具（同上连带）** | 同上 |
| 6 | `rpm payload LLVM 23.1.7` FAIL(1) | **工具（同上连带）** | 同上 |
| 7 | `rpm payload doctor exit0` FAIL(127) | **工具（同上连带）** | 同上 |
| 8 | `rpm payload doctor 0/0` FAIL(1) | **工具（同上连带）** | 同上 |
| 9 | `rpm payload LICENSE present` FAIL(1) | **工具（同上连带）** | `rpm -qpl` 已列 `/usr/lib/man-lang/LICENSE`（C 归档 rpm 载荷）；C 无 SBOM 为已知限制；C+1 起补 SBOM |
| 10 | `rpm payload LICENSE MITNC-1.0` FAIL(2) | **工具（同上连带）** | 同上 |
| 11 | `rpm manifest commit=C` FAIL(1) | **工具（同上连带）** | 同上 |
| 12 | `rpm manifest llvm 23.1.7` FAIL(1) | **工具（同上连带）** | 同上 |

- **产品/资产缺陷：0 项**（本轮所有失败均可在环境/工具层复现并解释；C 的 GHA/CI/WSL 证据与 clean VM 的 tar/deb/`rpm --root`/doctor 结果一致）。
- **F-04 保持 OPEN**；Lead 决策：接受本轮证据（不重跑）；Windows 交互/UAC/ISO、Fedora/RHEL/arm64/物理、clean VM hello、rpm payload 直接运行留环境/明早；管理员项搁置；不写通过。
- **配置/脚本注**：`run-offline.sh` 由 root 串口触发（自动 systemd 服务串口捕获异常未作证据）；资产/镜像/overlay 不入库；B/B-broken 为标注夹具（非候选资产）。

## 6. 边界

VM ≠ 真机/物理；QEMU TCG/WHPX 均非物理 CPU；GHA runner ≠ 持久 clean VM；WSL 非 clean OS；`-nic none` 仅 VM 离线；未使用管理员/UAC/提权；未改 CI/核心/dist/夹具/归档；C 固定 `b1d569b8`；B5 不入 C；F-01/F-03/F-04 保持 OPEN；不写通过；不宣告 Gate-L/Linux full/1.0/发布通过；C+1 待 Lead 决定（repair 481 Linux SBOM，post-C）。
