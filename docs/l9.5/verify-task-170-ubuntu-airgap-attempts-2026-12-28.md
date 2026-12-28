# task-170：Ubuntu 24.04 strict air-gap 尝试 3 次 — **未完成/如实 ENV**（phase1 通过；phase2 cloud-init 卡住；两次 harness 占位符/覆盖 bug）；Debian 12 = ENV（28KB 占位）；**不关 GL-01/GL-10；不称 clean；D398 待用户**

> 角色：verify-release（task-170；11:54 恢复）。**无付费；未占锁（12:19:07 释放 owner；之后未再占）；不关 GL-01/GL-10/Gate-L；不称 clean；D398 仍待用户。**
> **结论（如实）**：**Ubuntu 24.04 strict air-gap 未取得正式 PASS**。3 次尝试：①12:08 错误路径（vvfat 的 Fedora `run-offline.sh` 覆盖 seed 的 Ubuntu 脚本）→ 50/12/4（无效，已废）；②12:15–12:20 正确 Ubuntu 脚本但 ad-hoc seed 占位符未替换 → **26/6/2**（**6 项全是占位符比较误报**；产品项 `dpkg -i`/doctor 0/0/`--check`/`dpkg -r`/tar 安装卸载/残留/sbom 全 PASS；不计 PASS）；③12:20–12:33 固定 seed（占位符已替换）重跑：**phase1 成功**（marker=True、`SHA_CHECK_RC=0`、`ASSETS_SOURCE=local-disk`、`-nic none`）→ **phase2 在 Ubuntu no-net cloud-init `running 'modules'` 处卡住**（phase2.log 83,711B，自 12:30:42 不再增长；测试未跑）→ 12:33 按 Lead 指示停止自己的 qemu/python，保留日志。**Ubuntu 24.04 非 air-gap clean VM deb 32/0/2（task-154）仍有效**；**strict air-gap 缺口仍在 → ENV/未完成**。**Debian 12**：仅 `debian-12-genericcloud-amd64.qcow2` **28,672B 占位** → ENV（未跑 deb）。

## 1. 尝试记录

| # | 时间 | 结果 | 原因/判定 |
|---|---|---|---|
| 1 | 12:08 | 50/12/4 | stage 从 vvfat 拷 Fedora `run-offline.sh` 覆盖 seed 的 Ubuntu 脚本 → 在 Ubuntu 上跑 Fedora 62 项（无 rpm → C 组 12 失败）；**无效/已废** |
| 2 | 12:15–12:20 | **26/6/2** | 正确 Ubuntu 脚本，但 ad-hoc seed 未替换 `@CUR_COMMIT@/@CUR_SHORT@/@CUR_DEB_SHA@/@CUR_TAR_SHA@/@CUR_INSTALL_SHA@`；6 失败= A1–A3 sha 比较、B3/C3 commit 比较、B11 manifest 比较（全占位符误报）。**产品实证**：`VER: lanc 0.1.0 commit a000dd5f`、`LLVM 23.1.7`、doctor 0/0、`--check` PASS、`dpkg -i` exit0、`dpkg -r`、用户文件保留、tar 安装/卸载、sbom MITNC、残留 PASS、A4 expected.sha256 OK → **不计正式 PASS** |
| 3 | 12:20–12:33 | **phase1 PASS；phase2 无结果** | 固定 seed（占位符已替换）+ `C:\tmp\t170-ubuntu-seed-fixed.iso`；**phase1** 12:20:37→12:26:13：marker=True、SHA rc0、local-disk vvfat、`-nic none`；**phase2** 12:26:13 启动（`-nic none`），cloud-init `running 'modules'`（12:30:42）后日志停涨（83,711B），**测试未启动**；12:33 停止自己的 qemu/python（已无残留）；日志归档 → **未取得结果** |

- 尝试 3 停止后：`procs` 无 qemu/python/cargo；**`ai-write.lock` owner 不存在**（12:19:07 删除后未再写；尝试 3 用 `lockDir=C:\tmp\t170-nolock` 不占锁）；vv-a `run-offline.sh` 已恢复。
- 未再重试（按 Lead「不要无限重试」）；Ubuntu strict air-gap 需后续修 no-net cloud-init 或改用既有 HTTP-staging 方案；**本轮不声称通过**。

## 2. Debian 12

- 资产核查：`Man大文件\f04-cloud\debian-12-genericcloud-amd64.qcow2` **28,672B 占位**（无真实镜像）→ **ENV/USER**；未运行 deb；不伪造。

## 3. GL-01 / GL-10 矩阵更新（见 delta 文档）

- **Ubuntu 24.04 strict air-gap：未完成/ENV**（phase1 通过；phase2 no-net cloud-init 卡住；attempt2 产品项通过但 harness 占位符误报，不计 PASS）。
- 已做：Fedora 43 strict air-gap 62/0/3；Rocky 10.3 strict air-gap 62/0/3（task-168）；Rocky 9.9 52/10/3（完整工具链不支持）；Ubuntu 24.04 非 air-gap deb 32/0/2（task-154）。
- **Debian 12 ENV（28KB 占位）**；Windows clean VM/arm64 ENV；**不关 GL-01/GL-10/Gate-L；不称 clean；D398 仍待用户**。
- 残余：Ubuntu strict air-gap 缺口；attempt2 26/6/2 不作 PASS；Ubuntu no-net cloud-init 需修（可能用 network seed 或调整 cloud-init）；无锁/无进程残留；无付费。

## 4. 证据

本报告 + `verify-task-170-ubuntu-airgap-attempts-2026-12-28.json`；`verify-task-170-gl-01-gl-10-matrix-delta-2026-12-28.md`；归档 `Man大文件\task-170-ubuntu-airgap-attempts-2026-12-28\`（attempt3 phase1/phase2/run 日志、attempt2 result JSON、harness、SHA256SUMS）；脚本 `scripts\verify-task-170-ubuntu-airgap-clean-vm.ps1`；临时 seed `C:\tmp\t170-ubuntu-seed*.iso`。关联：task-154（Ubuntu deb clean VM）、task-168（Rocky 10.3）、task-143（air-gap harness）。
