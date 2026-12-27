# task-154（夜间续 ②）：**严格 air-gap Fedora 43 clean VM — 62 PASS / 0 FAIL / 3 NOTE**（两阶段均无 NIC；拆分 vvfat 本地盘 + cidata ISO seed）

> 角色：verify-release（task-154；D395）。**VM/TCG 单跑；非物理；非 Windows clean VM；不称 clean/Gate-L/1.0；不关 Gate；无付费；GAP-35 OPEN。**
> **结论**：**严格无网 air-gap 达成**（Fedora 43；QEMU TCG）：**phase1 与 phase2 均 `-nic none`**（`NET ifaces: lo`；`ADDR: lo 127.0.0.1/8`）；**资产全部来自本地 vvfat 分盘**（`/dev/vdb1` + `/dev/vdc1`；`ASSETS_SOURCE=local-disk`；无宿主 HTTP）；**cloud-init seed 用 cidata ISO（cdrom）**（无网络 seed）；**phase1 `SHA_CHECK_RC=0`、extract OK、marker True**；**phase2 离线 62 PASS / 0 FAIL / 3 NOTE**（与 task-143 Fedora 同套：tar 19、**rpm 15**、D180 回滚 19、残留 5、资产 5）。**补上 task-143「严格 air-gap 未达成」缺口**；仍未做 Ubuntu/Rocky 的 air-gap；非物理/非 Windows。

## 1. 设计（拆分方案，解决 vvfat FAT16 516MB 限制）

- 问题（task-143）：单 vvfat 目录 621MB > FAT16 容量 516MB → QEMU `Directory does not fit in FAT16`；当时回退宿主 HTTP staging（非严格）。
- 方案：
  1. **拆分 vvfat 目录**：`vv-a` 456.2MB（current.tar.gz 166 + current.rpm 124 + old-c4.tar.gz 166 + install.sh/expected/run-offline）→ `/dev/vdb1`；`vv-b` 165.2MB（current.deb）→ `/dev/vdc1`；
  2. **本地资产**：guest 以 `ro` 挂载（QEMU 侧 `fat:rw` — `fat:ro`+virtio 被 QEMU 拒绝 "Block node is read-only"；guest 只读，不写）；vvfat 暴露分区表 → 挂 `/dev/vdb1`、`/dev/vdc1`；
  3. **cloud-init seed**：`genisoimage -volid cidata`（user-data/meta-data；387,372B）挂 cdrom → NoCloud seed **无需网络**；
  4. **无 NIC**：两阶段均 `-nic none`；不启 user-net、不启 HTTP staging；
  5. 阶段脚本：`scripts\verify-t143-airgap-stage.sh`（扫 `/dev/vd*`/`/dev/vd*1` 找资产盘，复制到 /opt/t143，sha 校验，解包，marker）；离线脚本沿用 Fedora 套件（同 62 项）。
- 首次尝试失败并修正（如实）：①`fat:ro`+virtio → `Block node is read-only`；②挂整盘 `/dev/vdb` 非 FAT（vvfat 分区表）→ 改挂 `/dev/vdb1`/`/dev/vdc1`；③首次失败运行留下 13 pass/49 fail 记录（非产品；仅最终有效运行计入）。

## 2. 有效运行（全部成功）

- 镜像：Fedora 43 Cloud Edition（kernel 6.17.1-300.fc43）；fresh overlay 12G；QEMU TCG `-cpu max -m 4096 -smp 2`。
- phase1（22:52:43–22:55:28；no NIC）：`ASSETS_SOURCE=local-disk`；`ASSET_DEV=/dev/vdb1` + `/dev/vdc1`；`SHA_CHECK_RC=0`；`EXTRACT_CURRENT_OK`；`EXTRACT_OLD_OK`；`T143VM_PHASE1_STAGE_DONE`。
- phase2（22:55:28–23:00:49；no NIC；offline）：`NET ifaces: lo`；`ADDR: lo 127.0.0.1/8 ::1/128`；`=== MAN T143 FEDORA CLEAN VM OFFLINE TEST SUMMARY: pass=62 fail=0 note=3 ===`。
- 62 项同 task-143：A 资产 5；B tar 19；**C 原生 rpm 15**（`rpm -ivh` 无 --nodeps；doctor 0/0；sbom MITNC；`rpm -e`；用户文件保留）；**D D180 旧 C4→当前→回滚旧→卸载 19**（doctor 0/0）；E 残留 5。
- 如实小瑕疵：seed 内嵌的 offline 脚本沿用 Fedora 版，其 **NOTE 文案**仍写“not strict air-gap”；**实际隔离以 NIC/ifaces/本地资产/staging 日志为准（严格）**；仅文案陈旧，不影响测试项。

## 3. 残余

1. 严格 air-gap 仅 **Fedora 43** 验证；Ubuntu/Rocky 的 air-gap 未做。
2. vvfat FAT16 容量 → 必须拆分或换介质（ISO/FAT32）；非通用；未测 USB/光驱真实介质（QEMU vvfat 模拟）。
3. VM/TCG 单跑；非物理；非 Windows clean VM；未测断电/坏包/只读介质失败注入；**不称 clean/GL-01/GL-10/Gate-L/1.0**；GAP-35 OPEN。
4. Debian 12 clean VM 仍 ENV（镜像占位）；deb 已在 Ubuntu 验（见 `verify-task-154-ubuntu-deb-clean-vm-*`）。
5. 无付费；未关 Gate；未改代码/CI。

## 4. 证据

- 本报告 + `verify-task-154-airgap-clean-vm-2026-12-27.json`；归档 `Man大文件\task-154-airgap-clean-vm-2026-12-27\`（phase1.log、phase2.log、run.log、stage 脚本、user-data/meta-data、seed.iso、SHA256SUMS）。
- 脚本：`scripts\verify-t143-airgap-clean-vm.ps1`、`verify-t143-airgap-stage.sh`、`verify-t143-airgap-offline.sh`；资产 `C:\tmp\t143-vv-a`、`t143-vv-b`、seed `C:\tmp\t143-seed.iso`。
- 关联：`verify-task-143-fedora-clean-vm-2026-12-27.*`（Fedora 43 常规 staging 62/0/3）；`verify-task-154-ubuntu-deb-clean-vm-2026-12-27.*`（Ubuntu deb 32/0/2）。
