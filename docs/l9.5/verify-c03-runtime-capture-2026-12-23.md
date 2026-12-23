# FI-C03（运行时无强制自动更新/遥测/账号外连 —— 网络可用 + 抓包 + 套接字观察）：C+2 clean VM 结果（verify-release；2026-12-23 17:35 开工恢复后）

> 角色：并行 AI-2 `verify-release`（task-14）。Lead 17:35 恢复授权：**C03 抓包窗口现在可排（10–15min 隔离网络抓包；非 P0；不联网/离线检查安装器/lanc 无强制更新/遥测/账号外连；如实记录）**。C+2 冻结 E2=`be292d70`（源 F2b=`dee27428`；base C+1 E=`6881e9a3`）；**C+2 归档未改（IR-36 更正：本文件生成于 17:49，当时未变；18:23:25–20:07:36 归档/audit/fixtures `SHA256SUMS` 被硬链干跑改动、20:07 还原+复核；见 `verify-ir36-c2-archive-recheck-2026-12-23.*`）；C+2 非 release-ready/发布阻断；不写 29/29、F-04 全过、C+2 release-ready；P0 不 waiver；L2**。证据：本文件 + `verify-c03-runtime-capture-2026-12-23.json` + `verify-c03-runtime-capture-raw-2026-12-23.txt` + `verify-c03-static-audit-2026-12-23.json`（pcap 工作副本 `Man大文件/f04-vm/c03/c03b.pcap`，不入库）；C03 状态：**NEEDS_DRILL → 已执行（PASS，附 OS 后台流量归因与限制）**。
> 方法：Ubuntu 24.04.5 cloud clean VM（QEMU TCG；fresh overlay；**网络可用** user-net `10.0.2.15/ens3`）→ QEMU `-object filter-dump` 抓全量 pcap + guest `ss -tunap` 每 1s 采样 + 静态审计（install.sh / lanc / llvm-as）；随后安装/升级/回滚/卸载与 `lanc` 常用命令。
> **不夸大**：C03 不证明“绝对零外连”；观察到 **Ubuntu OS 后台外部流量**（snapd/DNS/NTP），已按 DNS/IP/进程归因；**未见安装器/lanc 发起的外部连接或更新/遥测/账号端点**。

## 1. 环境与方法

- **镜像/VM**：`noble-server-cloudimg-amd64.img`（607,831,552 B；sha256 `8b30889c…`）；QEMU TCG `-cpu max -smp 2 -m 4G`；overlay 12G fresh；cloud-init phase1 在线仅 staging（下载 C+2/C+1 tar + install.sh 到本地，解包）后 poweroff；**phase2 带 user-net + `filter-dump` 抓包**，串口 root 执行 `run-c03.sh`；结束 poweroff；**VM**（非物理）。
- **资产**：C+2 归档 `Man大文件\candidate-c2-be292d70`（tar 174,039,594 B `b5d58f0d…`；install.sh 来自 **C+2 树 E2** `dist/linux/install.sh`，未用修复后版本）；C+1 归档 `candidate-c1-6881e9a3`（tar 174,038,103 B `05971f24…`，仅作升级/回滚基线）；**未改 C+2/C+1/C 归档**。
- **时间对齐**：VM RTC 为本地时间（guest epoch = host/pcap epoch + 28800s；实测 guest_end 1798019361 ↔ host 17:49:21=1797990561）；pcap 已按 -28800 对齐；pcap 覆盖 17:46:50–17:49:10，测试窗口 17:47:15–17:49:21（对齐后 20 包在窗口内，11s 尾部未抓）。
- **测试操作（全部 rc0）**：C+2 install exit0；`lanc --version`=commit E2+LLVM 23.1.7；`doctor` 0 errors/0 warnings；`lanc new hello` exit0；`--check src/main.man` exit0；C+1 `--force` 升级 exit0；C+2 `--force` 回滚 exit0；`doctor` 0/0；`--uninstall` exit0（`bin/lanc` 不存在）。

## 2. 结果（`verify-c03-runtime-capture-*.json` + raw；pcap `c03b.pcap`）

- **pcap（91 包；17:46:50–17:49:10）**：DHCP 4、DNS 12（`api.snapcraft.io`、`ntp.ubuntu.com`）、TCP/HTTPS 52（185.125.190.108/109:443）、NTP 7（185.125.190.57 / 91.189.91.157:123）、未解析/链路本地 16。**全部外部流量=Ubuntu OS 后台**：**snapd**（`api.snapcraft.io`→Canonical 185.125.190.108/109:443）、**DNS**、**systemd-timesyncd NTP**（`ntp.ubuntu.com`/Ubuntu NTP）；**无** `lanc`/`install.sh` 目标或更新/遥测/账号域名端点。
- **窗口内（测试段）**：20 包 = HTTPS 7（apisnapcraft/Canonical，OS snapd 后台）、NTP 7、DNS 4、链路本地 2；**无安装器/lanc 相关外连**；窗口内 HTTPS 归因 OS snapd（DNS 查询 `api.snapcraft.io`；IP 属 Canonical；ss 无 lanc/install 进程；静态审计 0 端点）。
- **guest `ss -tunap`（每 1s；908 行/~100 快照）**：套接字持有者仅 **systemd-resolve（400）/systemd（200）/systemd-network（100）/systemd-timesyn（8）**；**无 lanc/install.sh/sh 套接字**；**非回环非监听套接字：空**；快照仅见 22/ssh、127.0.0.53/54:53、10.0.2.15:68、systemd-timesyn NTP。
- **静态审计（`verify-c03-static-audit-2026-12-23.json`）**：`install.sh` **0 URL / 0 网络/遥测/更新/账号关键词**；`bin/lanc`（C+2 tar）**0 URL**；关键词命中均为子串（sentry=`isEntry…`、segment=`l_borrow::Segment`/LLVM Segment）；`llvm-as` 仅 stock LLVM URL（`llvm.org`、`github.com/llvm/llvm-project`）与 `signing`/`isEntry` 子串；**无 telemetry/auto-update/account 端点**。

## 3. 判定（C03；非 P0；如实）

- **C03 PASS（限定）**：网络可用+抓包+套接字观察下，安装/升级/回滚/卸载与 `lanc` 常用命令全部成功；**未发现安装器或 `lanc` 的强制自动更新/遥测/账号外连**；唯一外部流量为 **Ubuntu OS 后台**（snapd/DNS/NTP，含测试窗口内），已归因；**不写“绝对零外连”**。
- **限制**：VM/user-net（非物理 air-gap）；OS 后台 snapd/NTP/DNS 存在；未做宿主侧 egress-deny/进程级抓包归因（HTTPS 加密，仅凭 DNS/IP/ss/静态归因）；覆盖 ~2min 测试窗口+启动，未覆盖长时运行/定时器；静态仅 install.sh/lanc/llvm-as（未穷尽 LLVM 600MB 库）；**C+2 非 release-ready/发布阻断；不写 29/29、F-04 全过、C+2 release-ready；P0 不 waiver；L2**。
- **建议（后续/非本线）**：如需“零外连”证据，用 egress-deny/隔离网络 + 仅本地资产做离线全流程（C+2 clean VM 已有 `-nic none` 离线安装/doctor/new；Windows 需宿主防火墙/离线）；长时观察 snapd/update 定时器。

## 4. 关联

- 29 FI 计划：`verify-29fi-execution-plan-2026-12-23.*`（C03 由 NEEDS_DRILL→执行；更新见后续提交）；FI-FIND-01/02 修复复测待 repair 交付（`verify-fi-fix-retest-*`）；Win 批次 Lead/用户；E01/E02 P0 主线/H3；H3 今晚 22:00 Lead 后台（verify 不启动）。

---

## IR-36 / IR-37 / P11 / P12 更正与更新（2026-12-23 20:2x；verify）

- **IR-36 更正**：本文件此前“C+2 归档未动/未改/归档未被修改”的声明，**在 18:23:25–20:07:36 区间不实**——C+2 归档/audit 与 F-02 fixtures a01/a02 的 `SHA256SUMS` 被 **repair-487 干跑经 NTFS 硬链**改为 592B/6 行（verify 18:20:40 干跑用 temp 副本，非写入源；verify 未写 C+2 归档/fixtures）。Lead 20:07 已还原为 **514B/5 行 `88ff6f05…`** 并打断硬链；C+2 其余 9 文件、C+1、C 未变；**C+3 不受影响（本文件 C+3 结论/哈希/clean VM 不变）**。
- **verify 复核（20:1x）**：C+2 `ARCHIVE-SHA256` **9/9 bad=0**；C+2 `SHA256SUMS` 5/5、`SHA256SUMS-linux` 3/3；provenance `sums_ok=true`；Strict `-ExpectCommit be292d70` **OK/0**；`fsutil hardlink list` 各仅自身；`C:\tmp\c3sim2`/`c3sim-archive` 已删；fixtures a01/a02 `SHA256SUMS`=514B/88ff；**副本复跑 A01/A02 检测成立**。详见 `verify-ir36-c2-archive-recheck-2026-12-23.{md,json}`、`verify-ir36-a01a02-rerun-2026-12-23.txt`、`verify-ir36-c2-strict-2026-12-23.json`、`verify-ir36-a01-strict-2026-12-23.json`、`verify-ir36-a02-strict-2026-12-23.json`。
- **更正范围**：凡本文件（或 verify 其他 C+2 期文档）称“C+2 归档未动/未改”者，均以 `verify-ir36-c2-archive-recheck-2026-12-23.*` 为准；**C+2 归档/fixtures 后续只读**；临时 sim 必须复制、**不得硬链**真实归档/fixtures；“未动”声明须有 hash/时间校验。
- **P11（`b831db43`）**：C+3/E4 交付/10 项/clean VM 19/19 复核通过；IR-31（P0）、IR-32（P1）、IR-33、IR-34 → **CLOSED_BY_REVIEW**；IR-35（本地重打边界）OPEN；IR-36 已还原+verify 复核（待 P12）；IR-37 已更正；C+3 **未冻结/未 release-ready/未发布**（冻结待 IR-37/P12；发布由用户）；F-02/F-03 OPEN；F-04 不变；P0 不 waiver；L2。
- **IR-37**：本批已更正 clean-vm JSON `candidate/trigger`→E4 `9b504a93`（原 E3 值保留于 `metadata_correction_IR37`）；readiness c3/c2 `c3_progress`→E4/local（E3 作废、历史保留）；runbook 标 E3/`candidate-c3-f989ef49` 作废并改为 E4/`candidate-c3-9b504a93`；readiness c3 计数按 Lead 口径 **4/24/0/4/1/0 不变**（REL-08/09 PARTIAL；C+2 readiness 保留 DEFECT 2 + IR-36 注）。
- **P12**：待 independent 复核 IR-36/IR-37/IR-35/C+2 保留/C+3 不变；C+3 冻结待 IR-37/P12。
