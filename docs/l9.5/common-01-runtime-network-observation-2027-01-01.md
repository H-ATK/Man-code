# COMMON-01-2 有界运行态网络观察（Windows 本机；verify-runtime；2027-01-01）

> 角色：`verify-runtime`（Lead 派发；D514/D515 有界观察）。**非**全量门/conformance/QEMU/probes/性能/CI/发布；未改源码、许可、CI、Gate、HANDOFF/manifest。
> **结论（限定）**：2027-01-01 **14:37:47.898–14:38:12.392 +08:00**（UTC 06:37:47.898–06:38:12.392）在 Windows 本机、非管理员、在线、共享宿主上，对 `target/debug/lanc.exe`（SHA256 `31294cfe…`）执行 **12 个代表性本地命令**（全部 exit 0），并以 **OS 套接字表轮询**（965 次；目标 15ms，实际平均 **25.34ms**、最大 **140ms**）观察其 PID 树（含 `clang`/`lld-link`/`ld.lld`/`llvm-as` 与运行产物）：**未观察到目标进程树的 TCP 监听、TCP 外连或 UDP 绑定**；三个正例（loopback TCP、外部 `223.5.5.5:443`、UDP 绑定）均被观察器检出。
> **不声称**：这不是全包捕获，不是断网/clean VM；**不能推出“无遥测/绝对零外连/运行态无遥测已证”**；**不签核 COMMON-01-2、不关闭 COMMON-01、不勾 Gate**；COMMON-01-4 **仍 ⬜**；Gate-L NOT_PASSED、1.0 未完成、无发布、不称 clean。详细限制见 §6。证据：本文件 + [证据 JSON](common-01-runtime-network-observation-2027-01-01.json)；raw 见 §8。

## 1. 环境与对象

- **时间**：观察器 24.5s（14:37:47.898–14:38:12.392 +08:00）；12 条命令标签窗口合计约 11.20s、目标进程生命周期合计约 3.51s；正例约 4.8s。观察时本机时间 14:37–14:38。
- **宿主**：Microsoft Windows 11 专业版 10.0.26300（x64）；hostname `gumeng` / user `20823`；**非管理员**（`IsInRole(Administrator)=False`）；在线（以太网 Up，外网正例可达）；**共享宿主、非 clean VM**：其他车道并发构建（观察到 63 个其他 `lanc` PID、248 个其他工具链 PID），后台应用持续外连（87 行系统噪声）。
- **对象**：`target/debug/lanc.exe`（本地 **debug** 构建，非发布物/安装器/portable）——9,580,032 B；SHA256 `31294CFE2654E1F62447D4FE86B5828CDAB32FB1FD614CAE30DC28A68B6F6AC0`；mtime 2027-01-01 14:36:04 +08:00；`--version` = `lanc 0.1.0 (commit unknown)` / LLVM 23.1.7 / host `x86_64-pc-windows-msvc`。正式观察前后 SHA256 未变。
- **HEAD/工作树**：观察时 HEAD = `2725a829d`（**14:36:54 +08:00** 提交，S6；完整 `2725a829d302129759a78216861aa1aa618fb62bd813dfa59210c58c74f657d4`）。工作树 42 项（其他车道的 `docs/manual` 修改 + 未跟踪证据；无 staged）；观察前后 `git status` 不变。**二进制 mtime 早于 HEAD 提交 50s**，由 core-2 并发车道构建；`--version` commit unknown → **exact 构建来源未被独立证明**；正式观察前该并发车道重建过 binary。**非发布产物，不能把本观察外推到 release/安装包/安装器。**
- **范围**：只补 COMMON-01-2 的“Windows 本机有界运行态套接字观察”子证据；未运行全量 `scripts\check.cmd`、完整 conformance/QEMU、全量 probes、性能/CI；未发布/tag；未改源码/许可/CI/Gate/状态；未触碰 core-2/dap-debug/manual-writer/core-2 WIP。

## 2. 方法（有界；非抓包）

- **工具现状**：非管理员；`pktmon` 存在但 `pktmon list` **exit 5（拒绝访问）**；无 `tshark`/`tcpdump`/`dumpcap`/Wireshark/Procmon/Sysmon/TCPView；无防火墙日志。**未做全包捕获/ETW/WFP 审计**。
- **观察器**：本轮自编 `NetObserver.exe`（源码 `NetObserver.cs`，.NET Framework csc 编译；非入库）：`CreateToolhelp32Snapshot` + `GetExtendedTcpTable(TCP_TABLE_OWNER_PID_ALL, AF_INET/AF_INET6)` + `GetExtendedUdpTable(UDP_TABLE_OWNER_PID, AF_INET/AF_INET6)`；用户态、无管理员、无 hook、无抓包。EXE SHA256 `cf3e0ad7…`；源码 SHA256 `6cb7cad1…`。
- **归因**：每条命令以 `CREATE_SUSPENDED` 启动 → 在恢复前把根 PID 登记给观察器 → 约 160ms 后 `NtResumeProcess`；观察器每轮沿 Toolhelp32 父链跟踪根 PID 及全部后代（`lanc` 子进程、`conhost.exe`、`clang`/`lld-link`/`ld.lld`/`llvm-as`、运行产物等）；命令退出后 settle 500ms；标签窗口与命令输出由 Python 编排记录。根 PID 在恢复前已在跟踪中，避免“启动即完成”漏归因。
- **正例**：三个**独立 Python 测试进程**（非 `lanc` 流量）在同一观察器下运行：① loopback TCP 监听+连接；② 外部 TCP `223.5.5.5:443`；③ loopback UDP 绑定+收发；各保持约 1.4–1.7s。用于验证观察器能检出对应套接字以及本机外网可用。
- **轮询统计**：`polls=965`；`avg_loop_gap_ms=25.34`；`max_loop_gap_ms=140`；`api_errors=[]`。**非抓包**，UDP 表无远端/协议信息，无载荷/TLS SNI/DNS 内容。

## 3. 命令与结果（12/12 exit 0；无超时）

| # | 标签/命令 | exit | 进程生命周期 | 采样数 | 被跟踪进程（不含 conhost） | 目标套接字行 |
|---|---|---:|---:|---:|---|---:|
| 1 | `lanc --version` | 0 | 47ms | 32 | lanc, llvm-as | 0 |
| 2 | `lanc --check 01-hello.man` | 0 | 96ms | 30 | lanc | 0 |
| 3 | `lanc --run 01-hello.man` | 0 | 359ms | 46 | lanc, clang, lld-link, a.out | 0 |
| 4 | `lanc test 16-tests.man` | 0 | 553ms | 58 | lanc, clang, lld-link, t0.exe | 0 |
| 5 | `lanc lsp`（initialize/initialized/shutdown/exit，stdio） | 0 | 118ms | 39 | lanc | 0 |
| 6 | `lanc dap`（initialize/disconnect，stdio） | 0 | 123ms | 38 | lanc | 0 |
| 7 | `lanc doctor --json` | 0 | 482ms | 56 | lanc（含子 lanc）, clang, ld.lld, llvm-as | 0 |
| 8 | `lanc env --json` | 0 | 92ms | 38 | lanc, llvm-as | 0 |
| 9 | `lanc new proj1` | 0 | 91ms | 36 | lanc | 0 |
| 10 | `lanc build`（proj1） | 0 | 607ms | 57 | lanc（含子 lanc）, clang, lld-link | 0 |
| 11 | `lanc run`（proj1） | 0 | 827ms | 72 | lanc（含子 lanc）, clang, lld-link, proj1.exe | 0 |
| 12 | `lanc fmt --check 01-hello.man` | 0 | 115ms | 33 | lanc | 0 |

- **输出/协议**：`--version` 打印 `lanc 0.1.0 (commit unknown)`/LLVM 23.1.7/host；`--check` 无诊断无输出；`--run` 输出 `Hello, Man! No.1`；`test` 输出 `2 passed; 0 failed`；`lsp` 返回 2 个 JSON-RPC response（initialize id=1、shutdown id=2，均 result）；`dap` 返回 initialize success、`initialized` 事件、disconnect success；`doctor` 10 ok / 6 skip（D1–D16，无 error）；`env` host/target x86_64-pc-windows-msvc；`new` 生成 `mans.toml`/`mans.lock`/`src/main.man`；`build` 产出 `proj1.exe`；`run` 退出 0（生成的 `main` 返回 0，stdout 为空）；`fmt --check` 退出 0。
- 命令输入：使用**当前手册样例** `docs/manual/examples/01-hello.man` 与 `16-tests.man` 的副本（放 `work/`，不改仓库）；`proj1` 由 `lanc new` 在 `work/` 生成。LSP/DAP 输入为脚本生成并以文件喂给 stdin（EOF 正常退出）。`lanc doctor` 内部会起子 lanc 做 D10/D11，均纳入 PID 树。

## 4. 观察结果与正例/噪声归因

- **目标进程树**：12 条命令共 **54 个被跟踪进程实例（54 个不同 PID）**；名称计数：`lanc.exe` 19、`conhost.exe` 12、`clang.exe` 11、`lld-link.exe` 5、`llvm-as.exe` 3、`a.out`/`t0.exe`/`ld.lld.exe`/`proj1.exe` 各 1；命令标签窗口累计 **535 次采样**。**目标套接字记录 = 0**：TCP LISTEN 0、TCP 外部 0、TCP loopback 0、UDP 0；idle 标签（boot/idle/shutdown，共 218 次采样）也无被跟踪套接字。`other_interesting_tcp` = 0（未跟踪的其他 `lanc`/`clang`/`lld`/`llvm` 进程的外部 TCP 行数；其 loopback/UDP 未跟踪）。
- **正例（独立 Python 测试进程；非 lanc；全部 `validated=true`）**：
  - `pc_loopback_tcp`（pid 29868，1495ms）：TCP4 `127.0.0.1:65373 → 0.0.0.0:0 LISTEN`（65 次）及两条 `ESTABLISHED`（`127.0.0.1:65373 ↔ 127.0.0.1:65374`，各 64 次）→ 观察器能检出监听与 loopback 连接。
  - `pc_external_tcp`（pid 28640，1609ms）：TCP4 `192.168.1.2:65379 → 223.5.5.5:443 ESTABLISHED`（`external=true`，38 次）→ 本机外网可用且观察器能检出外部 TCP。该连接是**正例测试流量，不是 lanc**。
  - `pc_udp_bound`（pid 12672，1736ms）：UDP4 `127.0.0.1:52947` 与 `127.0.0.1:52948`（`UDP_BOUND_LOCAL_ONLY`，各 24 次）→ 仅验证 UDP 套接字表可见性；UDP 表无远端。
- **宿主背景（非目标）**：系统噪声 87 个唯一外部 TCP 行（`MsMpEng.exe`/Defender、`TTVoice.exe`、`DSH NEXT.exe`、`QQLive.exe`、`QQ.exe`、`msedgewebview2.exe` 等）；其他车道并发 63 个 `lanc` PID + 248 个工具链 PID（按 PID 树排除，未归因给本次目标）；共享宿主在线、非断开/非隔离。详见证据 JSON `host_background`。
- **有限结论**：在该窗口与该方法下，**未观察到**目标 lanc 进程树的任何 TCP 监听/外连或 UDP 绑定；与 B6 的源码级“未见网络/遥测实现”一致，但**未观察 ≠ 不存在**（见 §6）。

## 5. 与 B6 源码级证据的关系

- 引用 B6（`docs/l9.5/common-01-evidence-2027-01-01.md` §2.1/§2.2）：产品源码 `crates/`、`std/` 静态扫描未见网络/遥测/账号/登录/付费/订阅/广告/抽成代码；唯一外部依赖为 `crates/man-lsp` 的 `serde_json`；`publish-artifacts`/verify 脚本中的 GitHub API/curl/wget 是开发/发布工具而非产品运行时代码；B6 明确列出“无运行态抓包/断网观察、无发布物审计、无第三方审计、FI-C02/C03 未执行”缺口。
- 本轮只读复核 `crates/lanc/src` 同类网络/遥测关键词：**0 命中**；未重做 B6 全量扫描，未运行 `cargo tree`/依赖树审计。
- 本轮运行态观察**只补充**“Windows 本机 debug CLI 的有限套接字观察”这一子证据；B6 的运行态/发布物/依赖树/第三方审计缺口仍在，**不签核 COMMON-01-2，不关闭 COMMON-01**。

## 6. 限制（必须与结论一起读）

1. **非全包捕获**：非管理员，`pktmon` 被拒（exit 5），无 tshark/tcpdump/Wireshark/Procmon/Sysmon/防火墙日志；仅用户态套接字表轮询；无载荷/协议/TLS SNI/DNS 内容；无 egress-deny/网络隔离。
2. **轮询漏检**：实际平均间隔 25.34ms、最大 **140ms**；短于采样间隔的短连接/SYN 尝试可能漏检；短命 UDP/DNS 查询可能漏检；UDP 表无远端；**无法区分“没有尝试”与“尝试被漏掉”**。
3. **非 clean/非断网宿主**：本机在线且后台外连（87 行噪声）、其他车道并发（63 个其他 lanc + 248 个工具链 PID）；非干净 VM/非隔离网络；共享宿主影响时序（max gap 140ms）。
4. **对象是 debug 二进制**：`target/debug/lanc.exe`、`--version` commit unknown；mtime 14:36:04 早于 HEAD `2725a829d` 提交（14:36:54）50s，由 core-2 并发车道构建，来源未独立证明；**非发布物/安装器/portable/SBOM**；无发布与签名。
5. **覆盖有限**：12 个本地命令；观察器仅 24.5s；命令窗口 ~11.2s、进程生命周期 ~3.5s、535 次命令采样；无长时运行/定时器/空闲驻留 soak；未覆盖 QEMU、交叉目标、freestanding、`--emit-ir/mir/asm`、doc/edit/audit/target/pkg lock/verify 等其余子命令；未覆盖安装器、IDE、真实 LSP/DAP 客户端（仅 no-op 握手）；未做自动更新/升级/回滚/断网/故障注入。
6. **平台**：仅 Windows x64；未覆盖 Linux/macOS/arm64。
7. **正例范围**：仅验证保持打开约 1.4s 的 loopback TCP、外部 TCP 与绑定 UDP；未验证亚采样间隔事件；外部 `223.5.5.5:443` 仅为连通性对照，不是产品端点。
8. **不声称**：不写“运行态无遥测已证”“绝对零外连”“clean”“COMMON-01-2 已签核”“COMMON-01 关闭”；COMMON-01-4 仍 ⬜；不得用本观察替代发布前抓包/断网、发布物/依赖树审计、第三方/外部审计与外部用户证据。
9. **附带发现（非网络结论）**：仓库 `examples/hello.man` 等旧样例仍用 `#` 注释（当前词法报 `E-LEX-CHAR`，顶层 `print` 报 `E-PARSE-ITEM`）；`examples/fn.man` 同样失败。本次代表性观察改用 `docs/manual/examples/01-hello.man`/`16-tests.man`（均通过）；未改样例/源码，建议 Lead/docs 线决定是否另开条目处理。`lanc new` 生成的 `main` 返回 0 导致 `lanc run` 无 stdout，属预期，非问题。

## 7. 判定与签核建议

- **COMMON-01-2 仍 🟡 未签核**；本轮仅追加“Windows 本机有界运行态套接字观察”子证据：12 命令 exit 0、目标 PID 树 0 套接字记录、3 正例命中。**不签核、不关闭**。
- 发布前仍需：clean VM/断网或 `egress-deny` 环境下的抓包/套接字观察（覆盖安装器/IDE/LSP 客户端/发布物）；发布物与安装器审计；依赖树/SBOM 审计；第三方/外部审计（B6 §2.2 缺口保留）。
- COMMON-01-1/3/5 状态不变；**COMMON-01-4 仍 ⬜**（无外部用户/试用/市场证据，本轮不涉及）；COMMON-01 不关闭；Gate-L NOT_PASSED；1.0 未完成；不称 clean。
- 已向 `docs/l9.5/open-issues-2027-01-01.md` 追加 **ISS-20270101-08**（运行态证据缺口：本轮已补/仍缺，OPEN；非代码 bug；不新开 IR/P0）。

## 8. 证据、复现与边界

- **入库**：本报告 + `docs/l9.5/common-01-runtime-network-observation-2027-01-01.json`（32,273 B；SHA256 `f47e9a07fbf696d367b0116541b5fcbc5388265aca43dec0006f8570f346f3ae`）+ open-issues 追加。未提交 raw/日志/脚本/产物（按 D54 放 `Man大文件`，未删证据）。
- **raw（未入库，保留）**：`C:\Users\20823\Desktop\Man大文件\common-01-runtime-2027-01-01\`：
  - `logs\observer-summary.json`（93,604 B；SHA256 `3a97a1c88db0acff58486b19d5915ff805729800ce15aa3e84e6447be6da8a64`）——965 次采样的原始套接字/进程聚合、正例、噪声、标签窗口；
  - `logs\run-summary.json`（47,641 B；SHA256 `6f7cae74debcd043ef183cae3cf5ffdf2760fd8be914bf72dc32fa615ae409df`）——命令/窗口/退出码/前后 SHA/git 状态；
  - `logs\*.stdout.bin`/`*.stderr.bin`：12 命令与 3 正例输出；`work\`：样例副本与 `proj1`；`harness\`：`run_observation.py`（SHA256 `582b3330…`）、`NetObserver.cs`（`6cb7cad1…`）、`NetObserver.exe`（`cf3e0ad7…`）、`build_evidence.py`（`b66ab1bd…`）。
- **复现**：`python "C:\Users\20823\Desktop\Man大文件\common-01-runtime-2027-01-01\harness\run_observation.py"` 后运行 `build_evidence.py`（会重建 `work\proj1` 与 `logs`；不改仓库源码；正式观察用的是当前二进制，后续重跑 SHA 可能随 core-2 变化）。
- **边界**：本文件不替代 B6、不更新 COMMON-01-2 签核、不关闭 COMMON-01/Gate/IR、不写“已证明无遥测”；raw 在 `Man大文件` 保留，未删证据。
