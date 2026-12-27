# task-154（夜间续 ①）：**Ubuntu 24.04 clean VM 上 deb 安装/使用/卸载/残留 — 32 PASS / 0 FAIL / 2 NOTE**（补 GL-01 deb 缺口；Debian 12 仍 ENV）

> 角色：verify-release（task-154；D395）。**VM/TCG 单跑；非物理；非 Windows clean VM；不称 clean/Gate-L/1.0；不关 Gate；无付费；GAP-35 OPEN。**
> **结论**：**Ubuntu 24.04.5 LTS clean VM（QEMU TCG；fresh overlay；phase1 宿主 HTTP staging → phase2 `-nic none`）**：**32 PASS / 0 FAIL / 2 NOTE**。**deb `ab9a7eb3…` 在 clean VM `dpkg -i` 成功** → `/usr/bin/lanc` 版本 `a000dd5f` + LLVM 23.1.7 → **doctor 0/0** → sbom MITNC @/usr/lib/man-lang → manifest=current → `--check` PASS → `dpkg -r man-lang` → `/usr/bin/lanc`/`lib/bin/lanc` 移除、用户文件保留、`dpkg -s` absent；另 current tar 快装/卸载 8/8、残留 3/3。**补上 task-143 Fedora 无 dpkg 的 deb 缺口（Ubuntu=Debian 系）**；**Debian 12 clean VM 仍 ENV/USER 缺口**（镜像 28KB 占位；需用户镜像）；Debian 12 之外发行版/arm64 仍缺。

## 1. 产物 / 运行

- 构建 `a000dd5f`（crates=B13-R2 `8653e167`；后 B13 test/docs-only；与 task-143 同批）；**deb `ab9a7eb30ab520728f1eebc984cab840b38c65cefa2e57c24dd5be29c06f07bb`**；tar `f22a7617…`；install.sh `062cb85b…`。
- 镜像 `f04-cloud\noble-server-cloudimg-amd64.img`（580MB）；OS **Ubuntu 24.04.5 LTS** kernel 6.8.0-155-generic；QEMU TCG `-cpu max -m 4096 -smp 2`；fresh overlay 12G。
- phase1 宿主 HTTP staging（`SHA_CHECK_RC=0`；`T143UBVM_PHASE1_STAGE_DONE`）；phase2 **`-nic none`**；串口日志 925+ 行；离线执行。
- **`pass=32 fail=0 note=2`**（`=== MAN T143UB UBUNTU DEB CLEAN VM SUMMARY: pass=32 fail=0 note=2 ===`）。

| 组 | 结果 | 要点 |
|---|---|---|
| A 资产（4） | 4/4 | deb/tar/install/expected sha 与宿主一致 |
| **B deb（17）** | **17/17** | **`dpkg -i current.deb` 成功**；`/usr/bin/lanc --version` = a000dd5f + LLVM 23.1.7；**doctor 0 errors 0 warnings**；dpkg installed；sbom MITNC @/usr/lib/man-lang；manifest commit=current；`--check` PASS；用户文件；**`dpkg -r man-lang` 成功**；`/usr/bin/lanc` 与 `/usr/lib/man-lang/bin/lanc` 移除；用户文件保留；`dpkg -s` absent |
| C tar 快查（8） | 8/8 | current tar `--prefix /opt/man-t143ub-tar` 安装/version/doctor 0/0/卸载/bin+lib 移除 |
| D 残留（3） | 3/3 | 无 `/usr/local/bin/lanc`、`/usr/bin/lanc`、`/etc/profile.d/man.sh`；仅剩用户文件 `/usr/lib/man-lang/user-keep.txt` |
| NOTE（2） | — | Debian 12 镜像占位 → Debian-specific clean VM 仍 ENV/USER；VM/TCG 单跑/非物理/非 Windows/非 Gate-L |

- 过程如实：首次运行因 harness 路径不一致（脚本 R=/opt/t143ub vs cloud-init /opt/t120）导致 9 pass/23 fail（harness bug，非产品）；修正路径后 **32/0/2**；仅后者计入。归档保留最终日志。
- 与 task-143 关系：Fedora 43 clean VM（62/0/3；rpm+tar+rollback）已验收（D394）；本次补 **Ubuntu deb**（32/0/2）；**Debian 12** 仍 ENV。

## 2. 残余

1. **Debian 12 clean VM 未做**（28KB 占位镜像；需用户提供真实镜像）；本次 Ubuntu 24.04（Debian 系）已验 deb；**Debian 12-specific**（apt/dpkg 版本差异）仍 ENV/USER。
2. 仅 Ubuntu 24.04 x86_64；`dpkg -i` 安装（未走 `apt-get install ./deb`）；未测 `dpkg --purge` 配置清理；未测 arm64；未测升级/回滚用 deb（D180 回滚走 tar，已由 task-143 Fedora 验）。
3. **VM/TCG 单跑**；非物理；非 Windows clean VM；**不称 clean / GL-01 / GL-10 / Gate-L / 1.0 通过**；GAP-35 OPEN。
4. 无付费；未关 Gate；未改代码/CI。

## 3. 证据

- 本报告 + `verify-task-154-ubuntu-deb-clean-vm-2026-12-27.json`；归档 `Man大文件\task-154-ubuntu-deb-clean-vm-2026-12-27\`（phase1.log、phase2.log、run.log、脚本副本、SHA256SUMS）。
- 脚本：`scripts\verify-t143-ubuntu-deb-clean-vm.ps1`、`verify-t143-ubuntu-deb-stage.sh`、`verify-t143-ubuntu-deb-offline.sh`（t120 harness 适配；R=/opt/t143ub 统一）。
- 关联：`verify-task-143-fedora-clean-vm-2026-12-27.*`（Fedora 43；rpm/tar/rollback）；`verify-task-120-linux-clean-vm-2026-12-27.*`（Ubuntu tar/rollback）。
