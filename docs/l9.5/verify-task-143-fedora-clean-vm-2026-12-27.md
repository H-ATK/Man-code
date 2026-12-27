# task-143（夜间并行 ①）：**第二发行版 clean VM — Fedora 43**：tar/原生 rpm/回滚/残留 **62 PASS / 0 FAIL / 3 NOTE**（deb 构包；Debian VM/严格 air-gap 缺口如实）

> 角色：verify-release（task-143；夜间窗口；D388/D390）。**VM/TCG 单跑；非物理；非 Windows clean VM；不宣称 clean/Gate-L/1.0；无付费；不抢 B13 门（测试期间 B13 活跃；仅 QEMU/只读脚本）；GAP-35 OPEN；B13 非 B9。**
> **结论**：**Fedora 43（Cloud Edition；kernel 6.17.1-300.fc43）clean VM（QEMU TCG；fresh overlay；phase1 宿主 HTTP staging → phase2 `-nic none`）**：**62 PASS / 0 FAIL / 3 NOTE**——当前树构建（`a000dd5f`；crates=B13-R2 `8653e167`）**tar 安装/运行/卸载/零残留**（19）、**原生 rpm 安装/使用/卸载**（15，`rpm -ivh` 无 `--nodeps`）、**D180 旧 C4→当前升级→回滚旧→卸载**（19）、资产/残留（10）全部通过。**deb 已构建（ab9a7eb3…）但未在 clean VM 安装**（Debian 12 镜像为 28KB 占位；Fedora 无 dpkg）→ deb-on-Debian 缺口；**严格 air-gap 未达成**（vvfat FAT16 516MB 容量 < 621MB 资产；回退宿主 HTTP staging + phase2 离线）→ 如实缺口/后续选项。

## 1. 产物（当前树构建；`a000dd5f` = D388；crates=B13-R2 `8653e167`）

| 项 | SHA-256 | 说明 |
|---|---|---|
| musl lanc | `635beb7c2184a5a44a2f87826da23a8f9bb050db6fd5446b3caacf1897d6f29d` | Windows 本机 `cargo build --release --target x86_64-unknown-linux-musl -p lanc`（MAN_COMMIT=a000dd5f） |
| **full tar** | `f22a7617f75a10d2e0be1d4ced0235822f289eee63c73470be7ccb5e7d6bc988`（174,441,514 B） | WSL `dist/linux/package-full.sh`（C2 LLVM 23.1.7；SBOM 14 files） |
| **deb** | `ab9a7eb30ab520728f1eebc984cab840b38c65cefa2e57c24dd5be29c06f07bb`（165.2 MB） | `make-deb.py --full-tree <extracted tar>`；结构审计 OK（ar 成员；sbom+LICENSE @/usr/lib/man-lang）；**未 clean-VM 安装** |
| **rpm** | `d4ade356955624784a95c66ed3e77a2fff91b0f5f62aa2b322aef71ad9071356`（123.7 MB） | `make-rpm.py --full-tree <extracted tar>`；**Fedora 43 原生安装/卸载通过** |
| install.sh | `062cb85bd8f70cc19ad05d3b08f25dfedec01ae1785b55cb77de25271d328470` | D180 更新/回滚流程 |
| 旧 C4 tar（回滚基线） | `3482de6732c91f0a775ccf3ea3f80730b848088fc5fa9b8425435dade8936393` | 历史 C4 候选，仅旧版本夹具；旧 install.sh 未用；**非 release** |
| 源码等价 | `git diff a000dd5f..HEAD -- crates/ ':!crates/lanc/tests'` = 空 | B13 R3/R4 后为 docs/test-only；构建代表当前代码（a000dd5f 后 HEAD 已进 B13 R5）；B13 非 B9 |

- 镜像/资产盘点：Ubuntu noble 580MB（task-120 已用 50/0/1）；**Fedora 43 556MB（本次）**；Rocky 9 619MB、Rocky 10 542MB（真实，未跑）；**Debian 12 qcow2 = 28,672 B 占位**（不可用 → Debian clean VM ENV/USER 缺口）。

## 2. Fedora 43 clean VM 运行

- 镜像：`f04-cloud\fedora\Fedora-Cloud-Base-Generic-43-1.6.x86_64.qcow2`（virtual 5GiB）；fresh overlay 12G；QEMU TCG `-cpu max -m 4096 -smp 2`。
- phase1（22:10:09–22:13:19；3m10s）：cloud-init NoCloud user-net；**ASSETS_SOURCE=http**（宿主 `10.0.2.2:8035`；**无外网访问**）；`SHA_CHECK_RC=0`；`EXTRACT_CURRENT_OK`；`EXTRACT_OLD_OK`；marker OK。
- phase2（22:13:19–22:18:55；5m36s）：**`-nic none`**；`NET ifaces: lo` only；`ADDR: lo 127.0.0.1/8` → 离线执行；串口 93KB/1399 行日志。
- **结果：`pass=62 fail=0 note=3`**（`=== MAN T143 FEDORA CLEAN VM OFFLINE TEST SUMMARY: pass=62 fail=0 note=3 ===`）。

| 组 | 结果 | 要点 |
|---|---|---|
| A 资产（5） | 5/5 | tar/deb/rpm/install/old sha 与宿主一致；`expected.sha256` 全 OK |
| B tar 新装/运行/卸载（19+1 NOTE） | 19 PASS | install /opt/man-t143；version **a000dd5f + LLVM 23.1.7**；**doctor 0 errors 0 warnings**；manifest commit=当前；sbom MITNC；LICENSE；`--check` PASS；`new hello`；用户文件保留；卸载/二次卸载幂等；`--run` ENV note（Fedora cloud 缺 host crt/gcc 链接前置；非产品失败） |
| **C 原生 rpm（15）** | **15/15** | **`rpm -ivh` 成功（无 --nodeps）**；`/usr/bin/lanc --version` a000dd5f+LLVM；doctor 0/0；`rpm -q` present；sbom `/usr/lib/man-lang` MITNC；manifest commit=当前；`rpm -e man-lang` 成功；`/usr/bin/lanc` 与 `lib/man-lang/bin/lanc` 移除；用户文件保留；rpm db absent（**C4 的 rpm NOTE/ENV 在本 Fedora 上不再复现**） |
| D D180 升级/回滚（19） | 19/19 | 旧 C4 装（`7539ff37`）→ 当前 install（`a000dd5f`，日志 D180 update）→ 旧 payload 回滚（`7539ff37`）→ 卸载；doctor 全程 0/0；残留干净 |
| E 残留/全局（5） | 5/5 | 无 bin/lanc、lib/man、/usr/local/bin/lanc、/usr/bin/lanc、/etc/profile.d/man.sh；仅剩用户文件 /opt/man-t143/user-keep.txt、/usr/lib/man-lang/user-keep.txt；/opt/man-t143-roll 空 |
| NOTE（3） | — | ①B12 `--run` ENV；②deb 未在 clean VM 安装（无 dpkg + Debian 占位）；③air-gap 未达成（见 §3） |

## 3. 缺口（如实）

1. **deb-on-Debian clean VM：未做**（Debian 12 镜像 28KB 占位；Fedora 无 dpkg）。deb 已构建+结构审计；可用 Ubuntu noble VM（现有）补 deb 安装/删除，或用户提供 Debian 镜像 → 当前 **ENV/USER 缺口**。
2. **严格 air-gap/本地介质安装：未达成**。尝试 `-drive file=fat:ro:vvfat`（本地盘）→ QEMU 报 **`Directory does not fit in FAT16 (capacity 516.06 MB)`**（vvfat 目录 621MB）。回退宿主 HTTP staging（仅宿主 10.0.2.2；phase2 `-nic none`）→ **不是无网络 air-gap**。后续选项：拆多个 <516MB vvfat 目录（多盘）、FAT32/ISO 镜像、或 tar-only vvfat（166MB）做 tar 本地介质安装；本轮未做。
3. **仅 Fedora 43**：Rocky 9/10 有真实镜像未跑；arm64/Fedora 以外的发行版仍缺。
4. **VM/TCG 单跑**；非物理/非 Windows clean VM；D180 回滚用旧 C4 tar（历史候选）作旧版本；**GAP-35 仍 OPEN**；**不宣称 clean / GL-01 / GL-10 / Gate-L / 1.0 通过**。
5. task-120 Ubuntu（50/0/1；B10-R2 1958cdb6）与本次 Fedora（62/0/3；B13-R2 a000dd5f）为不同构建/不同轮次，均单次 VM 证据；不合并为 “全 Linux 发行版通过”。

## 4. 证据

- 本报告 + `verify-task-143-fedora-clean-vm-2026-12-27.json`；归档 `Man大文件\task-143-fedora-clean-vm-2026-12-27\`（phase1.log、phase2.log、run.log、脚本副本、SHA256SUMS）。
- 脚本（新增/本线）：`scripts\verify-t143-fedora-clean-vm.ps1`、`verify-t143-fedora-stage.sh`、`verify-t143-fedora-offline.sh`（基于 task-120 harness 适配 Fedora；vvfat 本地盘尝试失败后改 HTTP staging）；构建目录 `C:\tmp\t143-a000dd5f`、`C:\tmp\t143-assets`、`\\wsl$\Ubuntu\tmp\t143-out`。
- 关联：`verify-task-120-linux-clean-vm-2026-12-27.*`（Ubuntu）；`verify-gate-l-other-key-blocks-t115-2026-12-27.*`（矩阵基线）；`verify-efi-stub-qemu-ovmf-feasibility-2026-12-27.md`；`verify-task-143-gl-09-10-11d-gap-matrix-2026-12-27.*`。
