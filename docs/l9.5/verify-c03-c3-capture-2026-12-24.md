# C03 抓包（C+3 clean VM：pcap + IPv4 egress-deny/LOG + 5min 静默观察）— verify；2026-12-24 07:3x（task-24）

> 触发：task-24（用户 07:2x“能并行的直接并行”）；C03 原为 C+2 限定 PASS（OS 后台外连未隔离）；本轮在 **C+3/E4** clean VM 上重做抓包 + **IPv4 egress-deny/LOG**，如实归因 OS 后台外连；**不写绝对零外连**；**不写 29/29/全过/发布**；P0 不 waiver；L2。
> 证据：本文件 + `verify-c03-c3-capture-2026-12-24.json` + `verify-c03-c3-capture-2026-12-24-raw.txt` + `verify-c03-c3-capture-2026-12-24-run.sh`；pcap/日志归档 `C:\Users\20823\Desktop\Man大文件\c03-2026-12-24\`（`c03-c3.pcap` SHA256 `5bc93a87…`；`SHA256SUMS`）；对照 `verify-c03-runtime-capture-2026-12-23.*`（C+2）、`verify-c03-static-audit-2026-12-23.json`。

> **v2 更正（2026-12-24 08:0x）**：v1 的 IPv4 LOG 规则在 DROP 之后（不可达），`EGRESS_ATTEMPTS=0` 不证明无尝试；pcap 结论保留；尝试/egress 证据以 `verify-c03-c3-capture-v2-2026-12-24.*` 为准（IPv4+IPv6 LOG+DROP+正控；OS 尝试 235 次归因；无产品尝试）。

## 1. 方法

- clean Ubuntu 24.04.5 cloud（`noble-server-cloudimg-amd64.img`；QEMU TCG `-cpu max -smp 2 -m 4G`；overlay 12G fresh）；phase1 在线 staging（C+3 tar `dc6e629c…` + 交付 `install.sh` `38645def…`）；phase2 **在线**：QEMU `-object filter-dump` 抓包（`c03-c3.pcap`）；串口 root。
- 时间线（guest 本地=host 本地）：`23:33:19` 首包（boot）→ `23:33:39` 测试脚本 START → 等 60s → **IPv4 egress-deny+LOG**（`iptables -I OUTPUT ! -o lo -j DROP` + `-m limit 1/sec -j LOG --log-prefix 'EGRESS: '`；规则已列印）→ 安装 C+3（payload 15 files；rc0）/version/doctor/new/--check → **静默 300s**（23:36:08–23:41:08）→ `dmesg | grep EGRESS` / `ss` → E03 注入（另文）→ uninstall（rc0 零残留）。
- 归因口径：pcap 按时间段（armed 前/静默窗口）+ 应用/端点/DNS 分类；`EGRESS` 日志=IPv4 被拦的*尝试*；`ss` 前后连接；静态审计（install.sh/lanc 无更新/遥测 URL；仅 bundled LLVM 的 llvm.org/github 字符串）。

## 2. 结果（pcap 142 包；独立解析）

| 段 | 时间（本地） | 包数 | 内容（独立解析） | 归因 |
|---|---|---|---|---|
| **armed 前**（boot+settle；含 staging 后 OS 启动） | 23:33:19–23:35:49 | **119** | DHCP 4；DNS 16（**api.snapcraft.io ×8、changelogs.ubuntu.com ×4、ntp.ubuntu.com ×4**）；**HTTPS 76** → `185.125.190.48/105/106:443`（Canonical/Ubuntu）；NTP 4；NTP6 3；其它 16（ARP/ICMPv6/MLD） | **Ubuntu OS 后台**（snapd refresh/changelogs、NTP、DNS、DHCP）；**无 lanc/安装器流量** |
| **静默窗口**（IPv4 egress-deny+LOG 期间） | 23:36:08–23:41:07 | **23** | **仅 IPv6**：DNS6 8（ntp.ubuntu.com；fec0::3:53）、NTP6 6（`2620:2d:4000:1::3f/40/41:123`）、其它 9（MLD/链路本地）；**IPv4 = 0**；`EGRESS` 日志 **0 条**；`ss` after：8 行全 OS、**NON_OS=0** | **OS IPv6 NTP/DNS 后台**；**IPv4 被 DROP 生效（0 尝试）**；**无 lanc/安装器/更新/遥测流量** |

- **关键发现（如实）**：`iptables` 规则**仅 IPv4**；**IPv6 未被阻断** → 静默窗口内 OS 的 IPv6 NTP/DNS（ntp.ubuntu.com + Canonical IPv6 NTP）仍发出并被 pcap 捕获；因此 **egress-deny 为 IPv4-only（不完整）**，**不写“绝对零外连”**；无 IPv6 产品流量；若需全协议 egress-deny 须加 `ip6tables`/nft inet。
- **产品侧**：安装（validated 15 files）/version（E4+LLVM 23.1.7）/doctor 0/0/`lanc new`/`--check` 均在 egress 环境执行；**无任何 lanc/安装器外连**（无 HTTP(S)/更新/遥测端点；pcap 中外部 HTTPS 仅 boot 期 Canonical OS 域；静默期仅 IPv6 OS NTP/DNS）；`--run` 因 clean VM 缺 `crtbeginS.o`/`-lgcc` 环境限制 rc1（见 E03-Linux 证据；非 C03 判定项）；`lanc build src/main.man` 为调用语法错（`build` 不接受文件参数；本轮不作 workload 结论）。
- 静态审计（2026-12-23；`verify-c03-static-audit`）：install.sh 0 URL；lanc 无强制更新/遥测字符串（仅 LLVM 内 llvm.org/github）；与 C+3 install.sh 同 hash（`38645def…`）。
- **判定**：**C03 C+3 = PASS（限定）**——**未观察到强制自动更新/遥测/产品外连**；捕获流量全部归因 Ubuntu OS 后台（IPv4 snapd/changelogs/DNS/NTP 在 armed 前；IPv6 NTP/DNS 在静默期因 IPv4-only 阻断）；无产品流量；**IPv6 未阻断/非绝对零外连**；非 P0；不 waiver。
- **限制**：单 VM/单次 5min 静默；IPv4-only egress 阻断（IPv6 漏）；VM/TCG；boot 期 OS 后台存在；`--run` clean VM 环境限制；无长时（数小时）观察；不写“绝对零外连/绝对安全”；不发布；P0 不 waiver；L2。

## 3. 关联

- **C03**：29FI FI-C03 已 EXECUTED_VERIFY（限定）；本证据为 C+3 补充/加强（原 C+2 证据 `verify-c03-runtime-capture-2026-12-23.*` 保留）；**不写 29/29**。
- **F-02/F-03**：F-02 余项见 `verify-f02-f03-remaining-2026-12-24.md`；F-03/F-02 仍 OPEN；不擅自关；C+3 内部冻结/未发布；D142 并行。
