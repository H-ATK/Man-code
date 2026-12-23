# C03 C+3 **v2**：IPv4+IPv6 egress-deny/LOG + 正控 + 5min 静默（修正 v1 LOG 顺序）— verify；2026-12-24 08:0x（task-24）

> 触发：Lead 同意可选 C03 全协议重跑（`ip6tables`）。**v1 更正**：`verify-c03-c3-capture-2026-12-24.*` 的 IPv4 LOG 规则在 DROP 之后（规则顺序错→LOG 不可达），故 v1 `EGRESS_ATTEMPTS=0` **不能**证明"无尝试"；v1 的 **pcap 证据仍有效**（armed 前 OS 后台；静默期 IPv4 无外发、IPv6 OS NTP/DNS 未阻断），**尝试证据以本 v2 为准**。
> 证据：本文件 + `...v2-2026-12-24.json` + `...v2-2026-12-24-raw.txt` + `...v2-2026-12-24-run.sh`；pcap/日志归档 `C:\Users\20823\Desktop\Man大文件\c03-2026-12-24\`（`c03v2.pcap` 35,770B SHA256 **`fe7564cd…`**；`c03-v2-run.log.txt` 64,280B SHA `f7543433…`；`SHA256SUMS` 9 文件）；**不写绝对零外连/29/29/全过/发布**；P0 不 waiver；L2。

## 1. 方法（修正）

- clean Ubuntu 24.04.5（QEMU TCG；fresh overlay）；C+3/E4 tar `dc6e629c…` + 交付 install.sh `38645def…`；phase1 staging；phase2 在线 + QEMU filter-dump pcap。
- 时间线（本地）：START 23:51:23 → settle 60s → **23:52:35 左右 arming** → 正控 23:52:37–41 → install/version/doctor/new/--check → **静默 23:53:47–23:58:47（300s）** → 收集/卸载 → DONE 23:58:49。
- **egress 规则（LOG 在 DROP 之前；IPv4+IPv6）**：`iptables -A OUTPUT ! -o lo -m limit 1/sec -j LOG --log-prefix 'EGRESS4: '` → `... -j DROP`；`ip6tables` 同（`EGRESS6: `）；`-S OUTPUT` 已列印（LOG 行在 DROP 前）。→ **v1 顺序错误已修**。
- **正控（证明 LOG/DROP 真生效）**：UDP 发送 `1.1.1.1:123`（v4）与 `2620:2d:4000:1::3f:123`（v6）→ 发送端 `PermissionError(1, Operation not permitted)`（被 DROP）；`dmesg` 出现 **EGRESS4 + EGRESS6 各 1 条**（`POSCTL_LOGS=2`）→ **IPv4/IPv6 LOG+DROP 均有效**。
- 归因：`EGRESS_ALL/EGRESS_OS` 计数（排除正控目的地址）；唯一 `DST:DPT`；pcap 分段（armed 前/后）；`ss` 后连接；`lanc` 无网络调用（静态审计同 v1）。

## 2. 结果（独立解析）

- **pcap 116 包**（`c03v2.pcap`；23:50:55–23:54:19）：**armed 前 115**（OS boot/settle：DHCP 4、DNS 16=api.snapcraft.io×8/changelogs.ubuntu.com×4/ntp.ubuntu.com×4、HTTPS 77→Canonical `185.125.190.108/109/48:443`、NTP 4、其它 14）；**armed 后仅 1 包**（`ff02::1` 链路本地多播；**无 IPv4/IPv6 单播 egress**；正控/OS 尝试均被 DROP 未上 wire）。
- **armed 窗口内尝试**（~6.5min；`dmesg`）：`EGRESS_ALL=236`，`EGRESS_OS=235`，正控 2（`EGRESS_TOTAL_AFTER_ALL=239` 含静默后卸载前 3 条 OS 尝试；排除正控目的后 235 条 OS 尝试）。唯一 `DST:DPT`：**DNS4 `10.0.2.3:53` ×117；DNS6 `fec0::3:53` ×108；NTP4 `185.125.190.56/57/58:123`、`91.189.91.157:123`（4）；NTP6 `2620:2d:4000:1::3f/40/41:123`（4）**——**全部为 Ubuntu OS 的 DNS 解析/时间同步重试**；**无 443/80/HTTP(S)/其它端口；无 lanc/安装器/更新/遥测尝试**。
- **产品侧**（全程在 egress 阻断下）：install rc0（payload 15 files validated）；version E4+LLVM 23.1.7；doctor 0/0；`lanc new`/`--check` rc0；**无任何产品外连尝试**；卸载 rc0 零残留；`ss` after：11 行全 OS、**NON_OS=0**。
- **判定**：**C03 C+3 = PASS（限定）**——**IPv4+IPv6 egress-deny/LOG 生效（正控验证）；OS 后台 DNS/NTP 尝试被阻断并如实归因（235 次）；无产品/lanc/安装器/HTTP(S)/更新/遥测尝试；post-arm 无单播 egress**。**仍不写“绝对零外连”**（OS 后台尝试存在，被阻断+记录；单 VM/单次 5min；VM/TCG；无长时观察）。C03 非 P0；不 waiver。

## 3. 与 v1 关系 / 限制

- **v1**（`verify-c03-c3-capture-2026-12-24.*`）：pcap 结论（pre-arm OS 后台 119 包；静默 23 包 IPv6 OS NTP/DNS；IPv4 无外发）**保留**；`EGRESS_ATTEMPTS=0` 因 LOG 规则在 DROP 后不可达，**作废/改由 v2 替代**；v1 文档已加更正注。
- **v2 限制**：单 VM/单次约 6.5min armed 窗口；VM/TCG；boot 期 OS 后台存在；OS DNS/NTP 尝试被拦（非无尝试）；无长时（数小时）；不写绝对零外连/绝对安全；C03 非 P0；不写 29/29/全过/发布；P0 不 waiver；L2。
- **关联**：`verify-c03-c3-capture-2026-12-24.*`（v1+更正）、`verify-winfi-round2-raw-review-2026-12-24.*`（Windows run1 raw 复核）、`verify-f02-f03-remaining-2026-12-24.md`；29FI 23/6/0/0；readiness 4/24/0/4/1/0；F-02/F-03 OPEN。
