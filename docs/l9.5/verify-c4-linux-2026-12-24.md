# C+4 Linux clean VM（QEMU TCG；Ubuntu 24.04.5；phase1 在线 staging → phase2 `-nic none` 离线）：**43 PASS / 0 FAIL / 1 NOTE** — 2026-12-24 17:4x（task-48；D175/D176）

> C+4 内部候选（pinned `7539ff37ec5d…`；archive `candidate-c4-7539ff37`；**含 IR-43 [P0]（R22 代码）→ 不可验收/非 release-ready/不可关闭；final DEFERRED；不重打；不发布**）。本报告仅补 **Linux clean VM 安装/卸载/零残留/SBOM/包校验/sums 证据**；**不构成 C+4 验收/通过/关闭**；不代签；P0 不 waiver；L2；C+3 冻结/C+2 只读。
> 环境：QEMU TCG（无 Hyper-V/KVM；`-accel tcg -cpu max -m 4096 -smp 2`）；Ubuntu 24.04.5 LTS cloud image（`noble-server-cloudimg-amd64.img`，fresh overlay 12G）；**phase1 在线 user-net 从宿主 HTTP 取 C+4 资产**（不 apt/不联网外网）；**phase2 `-nic none` 离线**（`NET ifaces: lo`、`ADDR: lo`、无默认路由）；VM/TCG，非物理/非 air-gap。**资产全部来自 C+4 archive**：tar `3482de67…`（174,204,804B）、deb `230d823e…`（173,015,770B）、`install.sh` `38645def…`（33,373B）；runner 先核 `SHA256SUMS-linux`（tar/deb/install）再启动；guest 内 D6–D8 再次核 sha。脚本：`scripts/verify-c4-linux-clean-vm.ps1`、`scripts/verify-c4-linux-stage.sh`、`scripts/verify-c4-linux-run-offline.sh`；探针/证据：raw `Man大文件\c4-linux-results\`（`phase1.log` sha `1843b332…`、`phase2.log` sha `04285951…`、`phase2-extract.txt` sha `bf4d3c9e…`、`run.log` sha `dd89e428…` + `SHA256SUMS`）；docs `verify-c4-linux-phase1-stage.txt`、`verify-c4-linux-phase2-serial-extract.txt`、`verify-c4-linux-run.log.txt`；JSON `verify-c4-linux-2026-12-24.json`。

## 1. 运行（17:39:30–17:47:47；phase1 17:39:31–17:43:36；phase2 17:43:36–17:47:47；TGUEST 时钟 ~+4s）

- phase1：`C4VM_PHASE1_STAGE_DONE 2026-12-24T09:43:40Z`（`NET_UP 1x2s`、`EXTRACT_OK`；下载 tar/deb/install.sh/run-offline.sh 到 `/opt/c4`；tar 解至 `/opt/c4/pkg`；marker `/opt/c4/staged`；poweroff）。
- phase2（离线）：`c4-test.service` → `/opt/c4/run-offline.sh`；`-nic none`；证据写 `/opt/c4/evidence.txt` 并在末段 `cat > /dev/console` 落 serial（避免 serial-getty 接管后旧 tty fd 丢输出）；`poweroff -f`。
- **结果：`pass=43 fail=0 note=1`**（`=== MAN C+4 CLEAN VM OFFLINE TEST SUMMARY: pass=43 fail=0 note=1 ===`）。

## 2. 分项结果（43 PASS；见 `verify-c4-linux-phase2-serial-extract.txt`）

**A. C+4 tar 全新安装/卸载（/opt/man-c4；A1–A16 PASS）**：`install.sh --prefix /opt/man-c4` exit0；`lanc --version` = **commit `7539ff37…` + LLVM 23.1.7**；**doctor 0 errors, 0 warnings**；installed manifest commit pinned；`lib/man/sbom.spdx.json` SPDX-2.3 / `LicenseRef-MITNC-1.0`；`LICENSE`（NO CLAUDE）；卸载 exit0；`bin/lanc`、`lib/man` 清除；**用户文件保留**；二次卸载幂等 exit0。
**C. C+4 deb 全新安装/卸载（Ubuntu 原生 dpkg；C1–C14 PASS）**：`dpkg -i` exit0；`/usr/bin/lanc --version` = commit `7539ff37…` + LLVM 23.1.7；doctor 0/0；SBOM 两路径 `/usr/lib/man-lang` + `/usr/share/man-lang` 且**内容一致**、MITNC；`dpkg -r man-lang` exit0；`/usr/bin/lanc`、`/usr/lib/man-lang` 不存在；**用户文件保留**。
**D. 包/sums/install.sh 校验（D1–D8、D5b/D5c PASS）**：`install.sh --help` exit0；payload validation（15 files）日志；tar payload manifest commit pinned + `sbom.spdx.json` MITNC + LICENSE；**D6 tar sha=`3482de67…`、D7 deb sha=`230d823e…`、D8 install.sh sha=`38645def…` 均等于 C+4 archive sums**。
**E. hello/包内工具（E1–E3 PASS）**：`lanc new hello` exit0；`.man` 工程创建；`lanc --version`；**NOTE/ENV**：clean Ubuntu 缺 `crtbeginS.o`/`-lgcc`，`lanc build` 基线可能失败（环境，非 C+4；E03 口径；build 未在本 VM 断言）。
**rpm**：未在 Ubuntu VM 原生/离线运行（guest 无 rpm；C+4 rpm `ca14c317…` 静态 WSL `rpm -qpl` 30 paths + archive audit；**NOTE/ENV**，与 C+3/C+2 同口径）；**不宣称 rpm 运行通过**。
**未做**：物理/真机/arm64/air-gap；Fedora/RHEL 原生；长时/断电；不写 C+4 release-ready。

## 3. 测试脚本修正记录（如实；非产品缺陷）

- run1/run2：**A5/A6 doctor 失败**（`D16 E-DOCTOR-MANIFEST：user-keep.txt 未列入 manifest`）——verify 测试 bug：把 `user-keep-c4` 写进了 **payload 目录** `/opt/pkg-c4`（被 install 当 payload 复制 → doctor 检出额外文件）；修正为安装后在 prefix 根 `/opt/man-c4/user-keep.txt` 创建用户文件。另修：serial-getty 接管 ttyS0 后旧 fd 输出丢失（改为证据文件 + 末段 `> /dev/console`）；runner `$P1`/`$p1` 变量大小写冲突导致 marker 误判（改名 `$ok1`）；phase1 marker 轮询。
- 最终 run（17:39–17:47）**43/0/1**；run1/run2 中间失败属测试脚本，不作为产品结论；未改产品/归档/C+3/C+2。

## 4. 结论/口径（D176）

- **verify 结论：C+4 Linux clean VM 安装/卸载/零残留/SBOM/包校验/sums PASS（43/0/1；VM/TCG；离线 phase2；rpm NOTE/ENV；E03 build NOTE/ENV）**。
- **但 C+4 含 IR-43 [P0]（R22 代码）→ 不可验收 / 非 release-ready / 不可关闭；C+4 final DEFERRED（待 R23 修复/用户是否新候选 C+5）；不重打；P0 不 waiver；不发布；L2**。本 Linux 证据为 C+4 构建/安装事实证据，**不构成 C+4 验收/通过/关闭**；待 independent/Lead 复核 C+4 final；C+3 冻结/C+2 只读；R20 HOLD；R23 WIP 未触碰。
- 限制：QEMU TCG/VM；phase1 在线 staging（非全离线；phase2 离线）；单次；rpm 未原生/离线运行；E03 build 环境 NOTE；非物理/非 air-gap；不写 release-ready。
