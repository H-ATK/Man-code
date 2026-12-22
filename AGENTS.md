# AGENTS.md — 开工须知

> **许可证（2026-12-21 用户决定）**：本仓库采用 **MIT + NO CLAUDE License（MITNC-1.0；SPDX `LicenseRef-MITNC-1.0`）**，全文见根目录 `LICENSE`：对除 Anthropic, PBC 及其关联方/代表/爬虫/训练评估管线外的所有人保留 MIT 风格权利，并明确排除 Anthropic。**属 source-available，不是 OSI 开源/FSF 自由软件**；此前文档中“MIT/开源”为历史口径，以 `LICENSE` 与 19 章 D92 为准。

> **D93（2026-12-22 用户决定：主线优先 + 1.0 兼容最大化 + 兼容隔离）**：先完成当前 Gate-L 核心主线（不因 ESP/其他兼容改顺序/挤占 P0）；主线核心完成后、1.0/BOMB-01 前做 **1.0 兼容批次**，尽量最大化但必须走独立 target/BSP/PlatformSpec/适配层（可选、非 TCB、可卸载、有支持矩阵与真机证据）；不改语言核心/不加设备特判、不把兼容债推给 1.x；**兼容源码统一放 `compat/<item>/`，一个兼容项一个目录，禁止混入 `crates/l-*`/内核/UI/驱动 core**（见 `compat/README.md`）；ESP32 RISC-V IMAC（C6/H2/C5/P4）为候选但需 BSP；Xtensa/8-16 位/XT/AT 默认不做；详见 `设计文档/19 §4.16`。

> **D94（2026-12-22 用户批准：32/64 位多架构兼容）**：主线核心完成后、1.0/BOMB-01 前做 **1.0 兼容批次**；目标 = **可移植二进制 + 构建期 AOT 翻译官**（MIR→C / MIR→LLVM / 胖二进制），优先覆盖有 C/LLVM 的冷门/DIY 32/64 CPU；**不默认运行时机器码翻译/VM**；目标 = 板卡 profile（不只架构），解析 fail-closed、不得静默回退宿主/VM；8/16 仍非目标；不新增语法、不改语言核心/Gate-L/D90；源码 `compat/portable-aot/`、`compat/fat-binary/`、`compat/portable-vm/`；详见 19 §4.17、12 §12.4.4-C、24 §5.4、14 §3.8.6。
>
> **D95（2026-12-22 用户批准：编辑器引导式嵌入式烧录助手）**：**先只读 probe/板卡 profile 识别目标**，禁止“烧测试镜像猜架构”；容量/保护/备份 → 目标确认后自检镜像 → 编译/擦测试区/烧用户程序/校验；识别不到/容量不足 fail-closed；无硬件可编译；未知架构多目标胖包（裸机仍需选板卡）；外部二进制只作高级模式、不保证；post-Gate-E/嵌入式轨道，非 Gate-L/Gate-E must；编辑器只调 flash service；源码 `compat/embedded-flash/`（编辑器/嵌入式）；详见 19 §4.18、编辑器 26.4.3/22 ED-61/13 §8.1.1。

> **D96（2026-12-22 用户批准：一套语言核心 + PC/嵌入式/服务器三平台分层）**：PC/桌面 = Pure+Man-App（Gate-S/P1–P5）；嵌入式 = post-Gate-E + BSP/驱动/UI + D94/D95；服务器 = 1.0 公共基础（GL-11c async/线程/TLS、GL-08 host std、C ABI/Cap/UserPtr 等）+ **完整 GAP-27，D102 校准纳入 1.0**（不进 Gate-L；BOMB 既有清单不变）。**不新增语法/关键字/方言；不把三平台提前到 Gate-L；不改 D72/D90/ED-53/ED-55；不新开 Gate；不把服务器/嵌入式塞进 1.0 核心**；性能/安全/简洁/易用硬约束；详见 19 §4.19、17 §5.4、22 GAP-27、24 §5.5。D96 仅战略/边界，不产生代码/验收数。

> **D97（2026-12-22 用户批准：五模式/目标能力/库使用矩阵 + 负例测试）**：模式隔离不靠自觉/目录；项目 mode 锁定 + 库 `kind`/`supported_modes`/`requires` + 目标 profile（`platform`/`modes`/能力）+ 编译器/包管理器/链接器/编辑器/CI 多层强制；嵌入不得误用应用/系统 UI/Pure App SDK/host std/宿主 OS API；目标能力不足/未知/8-16/模式不匹配 fail-closed；负例 D97-N01..N24；**不是新 Gate/Gate-L must、不新增第六模式/语法**；实现按 GL-08/GAP-16/GAP-20/GAP-22 + 编辑器五模式；当前未实现、不宣称已保证；详见 19 §4.20、24 §5.6、26.10/26.7.3、compat README。

> **D98/D99（2026-12-22 用户批准：单文件库包 `.manpkg` + 全量验证/模式强制）**：UI/驱动/库发布 = **单文件 `.manpkg`**（源码/IR + 可选目标静态对象 + manifest/签名/SBOM；**不是文件夹、不是通用 `.so`**；静态链接进应用/编辑器/ISO/固件；源码仓不提交构建产物；发 Releases/registry）；**安装/编译/链接强制**：签名/哈希/整包内容（所有模块/依赖，不只样例/被调用函数）/预编译符号/ABI/target/模式/禁用 API/宿主 libc/CRT/动态库，编辑器只是前端，包管理器/编译器/链接器/CI 同规则；**“跑一遍库”只作补充、不是主验证**（无独立入口/硬件/OS/安全副作用）；**不是 Gate-L/Gate-E must、不新开 Gate、不改语言语法**；当前无 `.manpkg`/验证器/registry；详见 19 §4.21/§4.22、14 §3.7.6/§3.7.7、24 §5.7、编辑器 26.11、驱动/UI 规划。

> **D100（2026-12-22 用户决定：Android native `.so`/JNI/NDK target 彻底取消）**：Android native target/`.so`/`--crate-type cdylib`/`#[jni]`/E-JNI/NDK/Bionic/Android App 打包验收全部取消，已从 01/02/03/14/18/19/24、规划清单、当前验收、CI/TODO 移除；**不进 1.0/Gate-L/GL-11/1.x；不新开 Gate/语法；不得恢复/排期/测试**；历史记录仅历史；恢复需用户新决定；C ABI/WASM/RZ/VM 不变；D98 `.manpkg` 不是 `.so`；详见 19 §4.23。

> **D101（2026-12-22 用户计划：1.0 完成语言设计清单全部线路；主线先、支线后）**：**1.0 = Gate-L 核心 + 全部主线/支线**；支线不推给 1.x；D93/D94/D97/D98/D99、待修/工具链/文档/测试/CI/打包均属 1.0；缺一项不算 1.0；**先完成主线核心，再做支线**（支线不得提前抢 P0；修复 AI 支线排在主线核心完成之后；恢复并行需用户明确）；不新增 Gate/不改 D90/语法/测试/BOMB must；**D102 校准：产品/平台线（编辑器/Pure/嵌入式/D95/服务器完整栈等）也纳入 1.0**（阶段按 D72/D96；BOMB-01 既有清单不变）；当前主线暂停 B3-R20、修复 AI 待命；详见 19 §4.24。

> **D102（2026-12-22 用户计划校准：1.0 覆盖语言设计清单全部项/全部线路；主线先、其他后）**：**1.0 完整交付 = Gate-L 核心 + 全部设计清单线路/产品线**（含嵌入式、编辑器、Pure/PC、UI/驱动、服务器完整栈 GAP-27、Man-App、N/MR/CC/UX、H4 等原 1.x 规划项）；**不推 1.x、缺一项不算 1.0**；**D96 的“服务器 1.x/不进 1.0”与 D101 的“产品线不纳入 1.0”条款由 D102 覆盖**；**主线核心先、其他线路后**（不抢 P0/资源；D72 阶段不变；修复 AI 支线排在主线后）；不新增 Gate/语法，不改 D90/测试，BOMB-01 既有清单不变；仍排除宏/L10、GPU/W2/原生游戏、P5/W3、完整 U5、认证等后-BOMB/非目标；当前主线暂停 B3-R20、修复 AI 待命；详见 19 §4.25。

> 给 AI 助手的常驻提醒。**每次开工前先读完这一页。**
>
> **源码边界**：只写本目录 `C:\Users\20823\Desktop\Man语言开发`。  
> 编辑器在 `Man编辑器开发`；应用+编辑器 UI 库在 `Man应用ui库`（GitHub `Man-ui-application`）；系统 UI 在 `pure系统ui库`；嵌入式 UI 在 `embedded系统ui库`；四驱动库在 `驱动核心库/通用驱动库/iso驱动库/embedded驱动库`；系统在 `Pure系统开发`。各仓源码不混放、不复制、不用路径依赖互相编译。

## 📢 2026-12-19 设计文档/规划清单已迁入项目仓（所有 AI 必读；旧路径失效）

> 用户 2026-12-19 决定：设计文档、规划清单不再放 Desktop 根 / workspace 镜像，全部放进对应项目仓。其他 AI 开工按新路径；**不要再用旧 Desktop 路径、不要复制回 Desktop/workspace**。
>
> - **语言设计文档**：`Man语言开发\设计文档\`（原 Desktop `Man语言设计文档`）；**共享规划清单**：`Man语言开发\规划清单\`（`Man三环Gate清单.md`、`Man语言-待修清单.md`、`Man语言暴力测试规划.md`、`Man交接清单.md`、`全栈炸弹首发与野蛮生长.md`、`BOMB-01全栈首发清单.md`、`Man-App应用版路线.md`）
> - **编辑器设计文档**：`Man编辑器开发\设计文档\`；**Pure 设计文档**：`Pure系统开发\设计文档\`
> - **应用+编辑器 UI 规划**：`Man应用ui库\docs\Man应用ui库-开发规划清单.md`；**嵌入式 UI 规划**：`embedded系统ui库\docs\Man-ui-embedded-开发规划清单.md`；**驱动库规划**：`驱动核心库\docs\驱动库-开发规划清单.md`
> - `workspace/` 只保留恢复清单/脚本/README；`workspace/design|gates|planning` 镜像已删除；恢复时设计文档/清单随项目仓一起 clone。
> - **双 AI**：`Man语言-待修清单.md` 新路径 = `Man语言开发\规划清单\Man语言-待修清单.md`；锁仍 `C:\Users\20823\Desktop\Man本地文件\ai-write.lock`；交接清单在 `规划清单\Man交接清单.md`。
> - 本次迁移的备份在 `Man本地文件\design-in-projects-backup-20261219-141939\`（仅历史，不再作为工作副本）。


## 🧹 轮末清理测试孤儿进程（强制；2026-12-15 用户要求）

> 用户明确：**每轮结束时必须把测试时启动的孤儿程序关掉**；否则残留进程会持续占用 CPU/GPU/内存，占用一直上涨。**未清理 = 本轮未完成，不得进入下一轮。**

1. **每轮收尾前**：检查本轮启动的所有测试进程/后台作业（包括正常退出、失败、超时、手动中断的测试）；等待短暂退出，仍存活的按 PID 终止；确认父进程已退出后无遗留。
2. **本仓库常见测试孤儿**（需逐个核对）：
   - `a.out`：常由 `lanc` 测试在 `%TEMP%\lanc-<pid>\a.out`、`C:\tmp\man-temp-*\lanc-<pid>\a.out` 或仓库临时目录生成；**不要只看进程名，必须看命令行/路径/父进程**；
   - `lanc` / `lanc.exe`（含 `lanc lsp`、`lanc dap`、`lanc run` 子进程）、`clang`/`ld.lld`、`rustc`/`cargo` 测试子进程；
   - `qemu-system-*`（QEMU 测试/内核启动必须超时并回收）；
   - 测试 harness、后台 `powershell`/`cmd`/`sh` 测试脚本、调试器、串口/日志跟随进程；DSH 后台作业。
3. **安全清理**（只清本轮/本仓库启动的进程；先查后杀）：
   - Windows 查看候选：
     ```powershell
     Get-CimInstance Win32_Process | Where-Object {
       $_.Name -eq 'a.out' -or $_.Name -match '^(lanc|qemu-system)' -or
       $_.CommandLine -match 'lanc-\d+|man-temp|lanc\\|target\\debug'
     } | Select-Object ProcessId,ParentProcessId,Name,CreationDate,CommandLine | Format-List
     Get-Process | Sort-Object CPU -Descending | Select-Object -First 10 Id,ProcessName,CPU,StartTime
     ```
     核对命令行/临时路径/父进程已退出后，按 PID 清理：`Stop-Process -Id <pid> -Force`（需要时 `taskkill /PID <pid> /T /F`）；PowerShell 作业 `Get-Job | Stop-Job | Remove-Job`；DSH 后台作业用 `job_kill`。
   - Linux/WSL：`ps -eo pid,ppid,pgid,etime,pcpu,cmd` 定位后，对**自己的 PID/PGID** `kill -TERM`，不退再 `kill -KILL`。
   - **禁止**无差别 `Stop-Process -Name a.out` / `pkill lanc` / `pkill qemu` 等全局按名杀：会误杀并行 AI、其他项目或用户程序。拿不准时先报告 PID/命令行/原因，不清理别人正在跑的测试。
4. **测试写法要求**：测试不得 detach 子进程；用超时/看门狗；`try/finally` 或 trap 在退出/中断时回收子进程树；QEMU 必须带超时并强制结束；`lanc lsp`/`lanc dap` 及管道必须显式关闭；临时目录测试后清理；不要用孤儿进程充当常驻服务。
5. **收尾证据**：每轮在 HANDOFF/轮次汇报里写清理前后候选进程数、已杀 PID/名称/原因；确认无本仓库测试孤儿；若无法清理，报告 PID/命令行/原因并阻塞下一轮。
6. **事故记录**：2026-12-15 发现 10 个孤儿 `a.out`（`%TEMP%\lanc-*` / `C:\tmp\man-temp-r164\lanc-*`，父进程已死、单进程 CPU 数百至数千秒），已清理；**恢复/复查时先看 CPU Top 与 `a.out` 路径**。
7. **禁止**：把“等它自己退出”当清理；把测试进程留到下一轮；用全局按名 kill；把后台测试脚本/服务忘在运行。

## 🤝 双 AI 协作（2026-12-19 用户设置；见 `Man语言开发\规划清单\Man语言-待修清单.md` 顶部“双 AI 简化规则”）

- **角色**：**主线 AI** = Gate-L 大题（P0 GAP-03/07/25、GL-11a/b/c/d、GL-11f–k、GL-08/09/10、手册/dogfood/契约、真机/性能/独立验证）；**修复 AI** = 待修清单/支线（DAP、`lanc test`、Vec/String 小缺口、manc CI、打包/文档修复）。
- **同仓库同路径（2026-12-19 简化规则；不拆 worktree、不新建交接文件）**：两个 AI 都在原仓库 `Man语言开发` 原路径。**主线 AI 把“需要修”的功能直接写进 `Man语言开发\规划清单\Man语言-待修清单.md` 原位置**；修复 AI 直接读、认领、修复、删除；**主线自己继续的留在 evidence**。
- **共享文件写前排队**：抢 `C:\Users\20823\Desktop\Man本地文件\ai-write.lock` 目录锁 → 重新读最新 → 改 → 原子写 → 释放；同一时间只一个 AI 写共享文件/提交/跑全量门。
- **提交规则**：禁止 `git add -A` / `git add .`；只 `git add` 自己明确拥有的文件；提交前 `git diff --cached --name-only` 核对；**WIP 未清零前禁止运行 `scripts\github-sync.ps1`**（其 `add -A` 会带入对方 WIP）；禁止 `git reset --hard`/`git checkout -- .`/`git clean`/`git push --force`/改 remote；push 被拒只处理自己的提交。
- **共享文件**：主线 AI 维护 `AGENTS.md`、`KNOWN_PITFALLS.md`、`HANDOFF.md`、`status/manifest.json`、`docs/l9.5/*`、`docs/manual/`、`21-实测记录`、`规划清单/`（三环、待修、暴力、交接）与 `workspace/restore`；`Man语言开发\规划清单\Man语言-待修清单.md` 两 AI 共用（主线写需修复项；修复 AI 认领/修复/删除；写前抢锁）。
- **测试/构建**：同一时间只允许一个全量门（`scripts\check.cmd` 约 400–700s）；另一个 AI 只跑定向测试；跑前看进程；轮末只清自己的孤儿（见上节）。
- **合并/验收**：Lead 合并/统一 push → 跑一次全量 `scripts\check.cmd` → 更新共享文档/清单；基线数字以 `status/manifest.json` 为准。

## 📌 规范来源（2026-12-11 切换，D28；2026-12-14 文档大改）
- **规范正文**：`C:\Users\20823\Desktop\Man语言开发\设计文档\`（**25 个文件**：01–19 规范、**22 规范缺口与冻结条件**、**23 并发/内存模型/ISR 契约**、**24 平台契约与 host std**、20/21 非规范台账、README 索引）。
  **设计以它为唯一依据**；权威顺序 = 仓库真实行为 + 实测 > 该目录（01–19 + 22 + 23/24）> 20/21 台账/历史。
- **旧单文件**：`新语言设计路径.md` 已由用户删除（D28）；只在历史沿革里引用，不再作为依据。
- **开工先读**：`HANDOFF.md` → `status/manifest.json` → 本文件 → `KNOWN_PITFALLS.md` → `Man语言开发\设计文档\README.md`
  → **01 章 §4.3（四条要求定义）** → 对应章（前端 03/04/05/07/08；语义 06/08/09/10/11；后端 09/12/13；工具链 07/14/15；**并发 23；平台契约 24**）→ `19` 章 D73–D81 + `22` 章 GAP。
- **改文档**：改新目录；新增 OQ 用 `OQ-U-##` 登记在 19 章；**当前值只引用 `status/manifest.json`，不在各章手写**。
- **文档状态（2026-12-14 大改后）**：01–24 + README（25 文件）；README 已重写为诚实索引；22 章 GAP-01..**31** 是规范侧出口（GAP-28..31 为 D88 当前 1.0/GL-11 系统语言补齐）；17 章 §3.6.2 是 1.0 验收门；**GL-04f 语法人体工程学 + GL-08 平台契约 + GL-09 地基硬化门 + GL-10 稳定性门 + GL-11 系统级语言补齐** 是 Gate-L 项；23 章（并发/内存模型/ISR）、24 章（平台契约/host std）是编辑器/Pure 的共同前置。
- **稳定性（2026-12-14 用户追加，D81；横切硬约束）**：稳定性优先于新特性。语义/安全子集/ABI/布局/工具链行为不得在补丁/小版本静默改变；破坏性变更只进 edition + 迁移；发布物可复现/可回滚/可离线/工具链可固定；**数据损坏、静默错值、无法启动、无法回滚 = P0**。对应 **GL-10 稳定性门**（17 章 §3.2.16.2）；不参与四要求排序，但任何要求不得以稳定性为代价。
- **地基硬化（2026-12-14 新增，用户要求）**：见语言 17 章 §3.2.16.1、22 章 §4.0。GL-09 覆盖：语义健全性（GAP-01/02/04/08）、并发/ISR（GL-04c+GAP-03/18）、能力/地址空间（GL-04d+GAP-07/23）、生命周期/分配（GL-04a+GL-08+GAP-06/17/20）、ABI/FFI（GAP-10）、工程模型（GAP-22/11）、调试（GAP-24）、编译器正确性（GAP-25）、规范/手册/契约（GL-05/06/07）。**GAP-26（形式化/认证）可选，不进 Gate-L**。地基不等于库/生态：库/驱动/板卡/网络/FS/GPU/UI/教程/用户/Windows 集成在地基之上，可后续长。
- **对外状态（2026-12-15，写死）**：语言**尚未对外公布、无公开版本、无公开用户**；当前**没有任何已发布版本**；**当前开发就是 1.0 本体**（不另设“冻结 1.0/1.0 后版本”）；1.0 是**内部验收名**（Gate-L 验收对象），**不是已发布版本**；当前 Gate-L 未过。对外材料只能写“开发中/Gate-L 未过/未发布”，不得写“1.0 已发布/可用/已采用”。**不是另起炉灶再写一个 1.0。**
- **1.0 范围（D82/D88，2026-12-15 用户明确）**：**当前开发即 1.0；不另设“1.0 冻结/1.0 后版本”**；**1.0 语言本体 = Gate-L 全部内容**（1.0 验收门 + L8 + L9 + L9.5 + GL-08/09/10/**GL-11 系统级语言补齐** + 手册 + dogfood + 契约生成 + COMMON-01）；**Man System（系统版）只走系统级语言方向**（内核/驱动/裸机 + OS 用户态系统服务）；**应用开发侧 = Man-App（应用版，Pure 应用；ED-56；独立版本，不并入 Gate-L）**；**D88：NLL、`Box`/`HashMap`/完整 std 系统子集、async/事件循环、编译期/静态/位域/const 泛型、真机/性能/独立验证、调试/测试/工具链直接进当前 1.0（GL-11；GAP-28..31）**；**宏/L10、Man-App 之外的应用/UI/WebView/脚本、服务器、本地 AI、GPU/加速器、认证 = 非当前/可选或非目标**；**能补的直接一次性补进当前 1.0**；详见 17 章 §3.7.2、19 D88。
- **D88 补充（2026-12-15 用户要求；2026-12-19 ED-56 校准）**：Man System 只走系统级；应用侧由 **Man-App（应用版）** 承担（不并入 Gate-L；ED-56）；**不新建评估文件**，系统能力直接补在原 `Man语言开发\规划清单\Man语言-待修清单.md` §0.0 / `Man语言开发\规划清单\Man三环Gate清单.md` GL-11 / 17/22/19；**当前开发就是 1.0，不设冻结门，不把系统缺口推到 1.x 再说**；应用/UI/L10/通用宏/C++ ABI/动态加载不纳入系统核心；应用走 C ABI/WASM/RZ/VM（D86）。
- **后续补足清单**：用户泛型/GL-04b、Drop 剩余/GL-04a、并发/GL-04c、Cap 撤销/GL-04d、包可见性/GL-04e、host std/GL-08 属 Gate-L；**地基门 GL-09**（GAP-23 地址空间/syscall/UserPtr、GAP-24 调试信息、GAP-25 编译器正确性）是 Gate-L 的补充地基；**D88 起 GL-11 直接进当前 1.0**：编译期/静态/位域/const 泛型（GAP-28）、NLL（GAP-29）、系统服务 std（`Box`/`HashMap`/完整 std 系统子集 + async/事件循环，GAP-30）、真机/性能/独立验证（GAP-31）、调试/测试/工具链、SMP/Cap/FFI/Drop 收口；**宏/L10/应用/UI/通用宏/C++ ABI/动态加载不纳入系统核心**；集中表见 17 章 §3.7.1/§3.7.2。
- **编辑器设计文档 v3.3（2026-12-19）**：`C:\Users\20823\Desktop\Man编辑器开发\设计文档\` 26 章 + README + 台账；路线收口为"Gate-L 后 E0 起全 Man，bootstrap 仅 mock/probe/夹具/benchmark"；新增 25 章（护城河/最小堡垒/退出策略）+ 26 章（项目中心与五模式：ISO/应用/嵌入式/驱动/库，均必做；ISO=ISO/镜像非 iOS；ED-48..60；三 UI 仓 app/system/embedded（编辑器 UI 库已合并入 app UI，ED-52）；四驱动库 core/common/iso/embedded；Pure 专用驱动进 iso；driver 模式无 UI；库模式不生成 driver）；24 章 Gate-E 改为可判定（命令/产物/CI/签核）；21 章 G 表重挂语言 GAP-01..31/GL；语言侧新增 **GAP-21（LSP 工程上下文与语言智能）**、**GAP-22（多包工程/目标选择）**。编辑器/UI 只消费发布物，不复制源码。
- **开放/商业定位（2026-12-14 澄清；2026-12-19 ED-54 战略转向）**：语言/编辑器/man-ui/Pure **全部 source-available（MITNC-1.0：MIT + NO Claude，2026-12-21 起；LICENSE 已落）**；**不圈钱、不做封闭生态/许可/账号/遥测锁定**；护城河 = **Man 语言根基 + 全栈垂直整合 + source-available 可自持（除 Anthropic 外 MIT 风格）**。**ED-54 后：全栈自持 + 开源开放 → BOMB-01 全栈炸弹 → 野蛮生长**；不再“先自用再市场”、不再“办公优先/P-O 优先门”；第三方可接入/分支；Windows 兼容走 VM/桥接；不指望厂商反向适配；市场投放/生态增长优先，不靠封闭收费墙。详细：`Man语言开发\规划清单\全栈炸弹首发与野蛮生长.md`、22 章 ED-54。三环清单已升级 v2：共同门 **COMMON-01**、GL-04a..f/GL-08/**GL-09 地基硬化门**/**GL-10 稳定性门**、GE-01..04、GS-M1..M4 + P1–P5；**不写工期**，只认门/依赖/证据（D78–D81，见语言 19 章）。
- **服务器系统软件（2026-12-14 补充；D102 校准纳入 1.0）**：服务器 **系统软件**（init/服务管理、设备服务、网络数据面、存储/安全服务、嵌入式服务器）按 D102 纳入 1.0；**不新增服务器专用关键字/语法，不改语言核心**；**async/事件循环/线程/TLS 基础已按 D88 进当前 1.0 GL-11c**；服务器 host 网络/FS/TLS/可观测/部署按 D102 纳入 1.0，登记 **GAP-27**（22 章）、方向见 17 章 §3.2.19、24 章 §9.3。**通用 Web/后端/控制面/云原生业务不是目标。**
- **UI 动画/画布/安装介质（2026-12-14 补充）**：man-ui U1 新增**动画原语 + 2D Canvas 核心**（U3 合成器负责系统动画，Pure 启动阶段负责开机动画，UI 库只提供可复用 `no_std` Canvas/DisplayList）；Pure **P4** 定义 ISO/U 盘安装介质、PE/Windows 可运行主安装器、开机动画；**编辑器只提供“构建安装介质”入口，不实现 ISO/安装器**。以上均在 Gate-L/Gate-E/Gate-S 之后，不进 Gate-S/Gate-E 当前验收。

## 🎯 四条要求（用户 2026-12-14 澄清，D73–D75；**最高优先级**）

> 与 01 章 §4.3、19 章 §2.4、22 章 GAP-06/17/19 一致。写代码/文档/评测/汇报都按这四条判定，不得自行降级或曲解。

1. **极致性能 = 可预测性能**：零隐藏成本（无 GC/异常/RTTI/隐藏分配）；与 C/Rust **同量级**；热路径经审计 `unchecked`/`unsafe` 可追平或超过 C；**不承诺全面超越 C**。证据必须是真实负载基准，不许微基准/改基准/waiver 充数（GAP-13）。
2. **安全 = 默认安全、用户放心写**：越界/整数溢出/未初始化/悬垂/数据竞争 = **编译报错或有定义失败**，**禁止静默错值**；安全默认不可关，性能出口只能显式 `unchecked`/`unsafe` + 理由 + 审计；**GAP-01/02/18 已关闭；GAP-03/07/25 是剩余 P0**，GAP-03/07 关闭前不得宣称"安全子集无 UB"。
3. **简洁 = 语法短、概念少**：27 关键字；无分号/`->`/`pub`/宏(v1)/隐式转换；冻结参考 ≤100 页；用户必学概念 ≤12；**不是功能少**（缺能力去 22 章登记，不许砍内核/驱动必需能力）。
4. **易用 = 表层语法人体工程学 + 编译器代管内存**：`@` 插值、表达式导向、模式糖、`fmt` 折行、强诊断；普通值 RAII 自动析构，**用户不用手动 malloc/free**；**不是傻瓜化/一行完成一个功能/隐藏分配/隐藏控制流/GC 魔法**（D74/D75）。
5. **裁决顺序**：安全 > 性能 > 简洁 > 易用；**易用糖必须编译期去糖、运行时零成本、无隐藏分配、格式化稳定，否则不进核心**（D74）；每个 edition 新糖 ≤5。

**红线**：不得为了让 demo 好看而把 GAP 写成已实现；不得用"产品级/不是玩具/v1 完成"自评；不得把 `Man语言开发\设计文档` 的当前数字手写进代码/文档（只引用 status）。
**并发/平台**：数据竞争/happens-before/ISR 借用/Send-Sync 见 **23 章**；host std/allocator/`PlatformSpec`/freestanding 见 **24 章**；这两章是 **GL-04c（并发）与 GL-08（平台契约）** 的规范正文，**未落地前不得开工编辑器/Pure**。

## ⚠️ 重大变更：项目已切换到 L 规划

**2026-12-09 起主线是 L0–L11 规划；2026-12-11 起规范正文改成 `Man语言开发\设计文档\` 目录（见上节 D28）。**
旧单文件 `新语言设计路径.md` 的 L0–L11 顺序与 D1–D18 仍然有效，但**细则以新目录为准**。

现有 `crates/` 下的 v0.1–v0.5 实现**保留为原型参照，不再是主线**。
它的架构（AST 直出 IR、codegen 用 `infer_kind` 猜类型、`print` 是语句、依赖 libc）
被规划第 2 节明确否定。

**新实现从 L1 起重开一套 crate**，架构：

```text
lexer → parser → AST → 名字解析 → typed HIR(TyId/Place)
      → MIR(CFG/Drop/checked op/layout) → 借用+能力+域 → 单态化 → LLVM IR
```

## 🌐 GitHub 同步（开发期强制，2026-12-12）

- **仓库**：`https://github.com/H-ATK/Man-code.git`（**SHA-256 对象格式**；不要用 SHA-1 重新 `git init`，否则会报 `mismatched algorithms`）。
- **本机网络**：`github.com:443` 被网络阻断，`origin` 已改为 SSH 别名 `gh-man-code`（`ssh.github.com:443` + deploy key）；**不要改回 HTTPS**。
- **改完源码/文档后**：运行 `powershell -NoProfile -ExecutionPolicy Bypass -File scripts\github-sync.ps1 -Message "..."`；只推 `main`。
- **只提交**：项目源码 + **工作环境文本**（每个项目仓内的设计文档/规划清单、脚本、配置、状态、测试/规划文本，以及 `workspace/restore` 恢复清单/脚本）。
- **工作环境备份（用户 2026-12-14 要求，最高优先之一）**：GitHub 要能恢复"整台电脑没了也能继续干活"的文本环境。
  - 备份内容：10 个项目仓（含各自的 `设计文档/`、`规划清单/`、`docs/` 规划）+ `workspace/restore`（恢复清单/脚本）+ 各仓库源码/脚本/配置；设计文档/规划清单已随项目仓，不再单独镜像。
  - 日常同步：设计文档/规划清单在各自项目仓内编辑、提交、推送；`workspace-manifest.json` 仅在恢复映射/检查项变化时更新；`sync-workspace.ps1` 当前 `mirrors=[]`（保留兼容），不再镜像设计文档。
  - 恢复：新电脑 clone 本仓库 → `powershell -NoProfile -ExecutionPolicy Bypass -File workspace\restore\restore-workspace.ps1 -BasePath C:\Users\20823\Desktop` → `环境准备\下载大文件.ps1` → `scripts\check.cmd`；10 个仓库（含设计文档/清单）回到原路径。
  - **不入库**：LLVM/Rust/QEMU 等工具链二进制、`target/`、`dist/out/`、日志/缓存、密钥/证书、本机 IDE 配置；工具链由 `环境准备\下载大文件.ps1` 重装（签名/SSH key 需重配）。
  - 详细说明与"哪些不备份"：`workspace/README.md`。
- **产物不入库**：用 `powershell -NoProfile -ExecutionPolicy Bypass -File scripts\publish-artifacts.ps1` 把 `dist/out/*` 传到 GitHub Releases 的滚动 `dev-latest` 预发布（替换附件，不 bump 版本、不建版本 tag）。
- **不提交**：`dist/out/` 打包产物、`target/`、编译中间文件、日志/临时文件、密钥、IDE 本地配置；由 `.gitignore` 与脚本双重拦截。
- **换行**：仓库使用 `.gitattributes` 统一 LF（`.cmd`/`.bat` 除外）；不要提交 CRLF 的 shell 脚本。
- **不要打版本 tag、不要按每次变动发 Release、不要 bump 版本号**（开发期）。
- 推送失败（认证/网络）→ 停下报告；**不 force push、不改 remote、不重新 init**。

## 📦 语言安装器（D53，强制）

- **对外默认 full 自包含**：安装包必须带私有 LLVM/LLD、std、host sysroot/CRT、私有 VC runtime（或静态 CRT）。
- **用户依赖为零**：装完 Man 不需要再装 Rust/LLVM/Clang/VS/GCC；slim 包只给已有 LLVM 的开发者，不得当默认。
- **LLVM 属于语言，不属于编辑器**：编辑器只调用 `lanc` CLI/LSP；不要要求用户为编辑器单独装 LLVM。
- **查找顺序**：`MAN_LLVM` → `MAN_HOME/lib/man/llvm/bin` → `PATH`；`doctor` 必须用同一套。
- **可安装也可主动卸载（D61，强制）**：安装器写 `install-manifest.json`；卸载器只按 manifest 删除安装器自建的文件/目录/PATH/环境变量/快捷方式/注册表/缓存；用户工程不动；卸载后 PATH/环境变量/目录/注册表回到安装前；可重复卸载；升级清旧文件。
  **Linux tar 已落地**（`dist/linux/install.sh` 写 manifest、`--uninstall` 白名单、`--modify-path` 标记块；
  `dist/linux/install-smoke.sh` ALL PASS，见 `docs/l7/install-d61-2026-12-13.md`）；
  **Windows 便携 zip 已落地**（`dist/windows/install.ps1` 同 schema + 用户 PATH 精确增删；
  `install-smoke.ps1` ALL PASS）；**零残留快照验收已落地**（`install-snapshot.sh` /
  `install-snapshot.ps1`：卸载后 HOME/真实 PATH/env/快捷方式逐项回到安装前，ALL PASS）；
  **Inno 安装包已落地**（`inno.iss` 编译通过，`[Code]` 写 manifest + `[UninstallDelete]` 清空目录，
  `inno-smoke.ps1` 静默装/卸 ALL PASS；静态 CRT 前置）；**真实 Linux 已实测**
  （`scripts/linux-install-smoke.ps1` 在 QEMU+Alpine 里 ALL PASS，31 条断言）；
  **仅剩干净 Windows VM 端到端**。
- **当前缺口**：`dist/package.ps1` 仍只打 slim，`find_tool()` 只查 PATH；full 包/干净 VM 验收完成前不得宣称"开箱即用/生产"。

## 🧰 开发工作区（D54，强制）

- **仓库内只放源码/文档/测试/脚本/配置**；`target/`、`dist/out/`、日志、临时文件、密钥不入库。
- **非项目文件**：临时测试文档、截图、笔记、一次性实验脚本、下载/解压内容、备份，一律放 `C:\Users\20823\Desktop\Man本地文件\`（大文件放 `Man大文件`）；**不要往项目目录加无关紧要的东西**。
- **大文件放仓库外**：默认 `C:\Users\20823\Desktop\Man大文件`；根目录 `环境准备\下载大文件.ps1`（中文名）按清单下载 LLVM，并建立 `target`/`dist/out` 目录联接。
- **Rust 也由脚本准备**：缺 Rust 1.100.1 时，`下载大文件.ps1` 用 rustup/rustup-init 安装（不改系统 PATH，只改当前会话）。
- **不在源码目录下载大文件**；`target`/`dist/out` 在仓库里只是本地 junction，`git status` 必须保持干净。
- 首次开工：`powershell -NoProfile -ExecutionPolicy Bypass -File 环境准备\下载大文件.ps1`；要在当前终端保留 `MAN_LLVM`/`PATH`，用点源：`. .\环境准备\下载大文件.ps1`。
- 其他项目仓库只放 `环境准备\检查环境.ps1`，依赖已安装的 Man full 包，不重复下载 LLVM。

## 🧠 编译器主从（D55，强制）

- **主力/官方编译器 = stage0**：`crates/` 的 Rust 实现编出的 `lanc`；构建、编辑器、发布、CI 全部只认它。
- **自编译 = 秀肌肉/验证**：`bootstrap/` 的 Man 编译器由 stage0 编成 stage1、stage1 编 stage2；只用于证明 Man 能自编译、固定点一致、能暴露语言大缺陷。
- **自编译编译器不得当主力**：不替换 `lanc`，不作为安装包/编辑器默认，不把 stage1/stage2 二进制入库（D52）；失败不阻塞主线。
- 新关键字/特性先改 stage0；bootstrap 源码在验证阶段同步。
- **规则同步**：改完本文件立即运行 `powershell -NoProfile -ExecutionPolicy Bypass -File scripts\同步AI规则.ps1`，不要只留本地。

## 🎨 UI 库（U1/U2）规则（D56；2026-12-19 应用/系统拆分）

- **UI 三仓（2026-12-19 用户决定）**：应用 UI = `H-ATK/Man-ui-application`（本地 `Man应用ui库`）；**编辑器 UI 库已合并入应用 UI 库（ED-52）**：编辑器 UI 需求/专用控件归 `Man应用ui库/docs/editor-ui-requirements.md`；编辑器仓库只保留产品/工作台集成，不写 UI 库、不另立编辑器 UI 仓；系统 UI = `H-ATK/Man-ui-pure-system`（本地 `pure系统ui库`）；嵌入式 UI = `H-ATK/Man-ui-embedded`（本地 `embedded系统ui库`，2026-12-19 已建）；三仓不混放。语言仓库不写控件/布局/渲染/主题源码；driver 模式无 UI。
- **开发 UI 库前先读**：`C:\Users\20823\Desktop\Man应用ui库\docs\Man应用ui库-开发规划清单.md`（应用+编辑器 UI；**2026-12-19 起系统 UI 另仓，U3/U4/系统合成器不归应用 UI 仓库**）+ `Man应用ui库\docs\editor-ui-requirements.md`；系统 UI 以 `Man-ui-pure-system` 规划为准；嵌入式 UI 以 `Man-ui-embedded` 规划为准（后续）；**不建 Man-ui-library；不预建 Man-ui-core**（按需）。
- **用户要求（2026-12-14；2026-12-19 拆分）**：编辑器/应用 UI、Pure 系统 UI 与嵌入式 UI **都用 Man 写**；Rust/TS 只允许一次性 prototype，**不得进入 UI 核心或发布包**；应用 UI core 保持 **portable/no_std**；**系统 UI 是否复用同一 core 由系统 UI 仓库另定**。
- **语言 AI 的职责**：只补 UI 所需的语言能力（L8 容器、GL-04a RAII、GL-04c 并发、**GL-08 平台契约/host std/FFI/原生链接**、GL-04f 语法人体工程学）；缺能力登记 OQ/GAP，不替 UI 库写控件，不用 Rust/脚本绕过。
- **顺序**：应用+编辑器 UI 的 U0→U1→U2→E0 属 Gate-E（Gate-L 后）；U2 host backend 等 GL-08；Gate-E 前不写驱动/嵌入式 UI/Pure 实现；**嵌入式 UI 是 post-Gate-E 非阻塞轨道**（目标/BSP 后；与 Pure 并行，不阻塞 Gate-S）；系统 UI 在 Gate-S 后/P1–P4；编辑器/应用消费应用 UI 发布包；Pure 消费系统 UI 发布包；嵌入式消费嵌入式 UI 发布包；不复制源码。
- **边界**：**U3/U4 与系统 UI 归 `Man-ui-pure-system` 另仓；嵌入式 UI 归 `Man-ui-embedded` 另仓；三 UI 仓不混用、不复制**；编辑器只提 `MU-REQ`，不实现第二套控件；`lanc test` 为 MVP+（第 187 轮：单文件 `#[test]`；第 190 轮：`--list`/`--filter`/`--exact`；第 193 轮：`assert(cond)`（BI-26）；第 198 轮：`--jobs` 并行/失败时 stdout+stderr/多文件与目录递归发现；第 200 轮：`--timeout`（默认 60s/0=不限）；第 203 轮：`assert_eq(a,b)`（BI-27；同类型标量）；仍无参数化/断言宏/失败消息/shuffle/跨文件 fixture/自动 handler 注入），UI 测试仍先走外部 harness，语言侧继续补。

## 🚗 驱动与语言边界（D57）

- **驱动源码在四个驱动库仓（2026-12-19 直接拆，ED-51）**：`Man-driver-core`（HAL/核心）/`Man-driver-common`（便携外设）/`Man-driver-iso`（ISO/Pure 系统驱动，**含 Pure 专用**）/`Man-driver-embedded`（嵌入式专用）；**Pure 仓库不再拥有驱动实现**（只保留驱动宿主/DriverOps/系统集成/镜像打包）；BSP 留 ISO/嵌入式/板级项目；语言/UI/应用仓库不写驱动，也不为每个驱动改编译器。
- **写驱动不需要改语言源文件**：驱动是 Man `.man` 源码；缺的是语言/运行时原语时才改 stage0（见下）。
- **驱动需要的语言原语**：`Volatile<T>`/`Mmio<T>`/volatile place、`Cap<Mmio<T>>`、内存序/`fence`（原子已有部分）；这些是**一次性语言能力**，不是每个驱动一份补丁。
- **系统侧**：APIC/IOAPIC/MSI、DMA/IOMMU、PCI/ACPI、物理页分配器、驱动宿主/DriverOps 都是 `Pure系统开发` 源码，不是语言编译器源码。
- **实现顺序（2026-12-19 审查）**：四个驱动库实现全部 **post-Gate-E**；B0 启动必需驱动是 Pure S0/M1 交付（Gate-E 后、GS-M3 宿主前），不是 Gate-S 入口前置；common/embedded 与 Pure 并行；不早于 Gate-E。
- **发布形态**：四驱动库独立发布包（D57 的“早期随系统、后拆”已由 ED-51 提前为直接拆）；ISO 消费 core/common/iso；嵌入式消费 core/common/embedded；Pure 消费 iso（+common），镜像构建时链接/内置启动必需驱动（实现仍在 iso 驱动库）；BSP/启动板级代码留 ISO/板级项目；不做一驱动一仓。
- **驱动覆盖优先级（D58）**：P0 GPIO/UART/定时器/中断/I2C/SPI/PWM/ADC → P1 DMA/MMIO/PCI/framebuffer/block/input/network → P2 USB/audio/RTC；P3 WiFi/GPU/camera 不承诺。
- **平台顺序**：x86 QEMU/UEFI → 一个 Cortex-M → 一个 SBC；不铺全硬件。
- **语言只补原语**（`Volatile`/`Mmio`/`fence`/`packed`/函数指针/更多 ARM 目标），不按驱动加语法。

## 🧪 暴力测试（D66）

- **H0 确定性 smoke**：每次 `check.cmd` 必跑；不是 coverage fuzz。
- **H1 结构化语法 fuzz（已落地，第 124 轮）**：`crates/lanc/tests/fuzz_h1.rs` 确定性生成器
  （if/while/嵌套块/helper/算术 + 30% 非法 token/未配对括号/超长标识符），每例子进程 `lanc --check`，
  只允许退出码 0/1/2，禁 panic/超时；`check.cmd` 每次**串行**跑 120 例，`scripts/fuzz-long.ps1`
  跑 2000 例（`#[ignore]` 长跑）。失败用例落盘 `tests/fuzz-regressions/`。H3 压测已落地（第 126 轮），1.0 门复核仍待做。
- **H2 差分（已落地骨架，第 125 轮）**：`crates/lanc/tests/fuzz_h2.rs`（`#[ignore]`，不进 check）：
  生成有定义行为的纯整数/分支/循环程序（掩码防溢出、除数非零、移位 <8、定界循环），
  同逻辑生成 Man+C；每例跑 Man `-O0/-O2` + clang `-O0/-O2`，**四路退出码必须一致**；
  `scripts/fuzz-long.ps1` 夜间 30 例（约 6 分钟/例均 13s；扩量需先做编译复用）。
- **H3 压测（已落地，第 126 轮）**：`crates/lanc/tests/stress_h3.rs`（`#[ignore]`，`scripts/stress-h3.ps1`）：
  1 万函数 / 1 万字段 struct / 10 万行单函数 / 200 层嵌套，记录耗时+峰值工作集；
  实测 10k 函数 **3.0s/145MB**、100k 行 **3.3s**、10k 字段 0.5s、200 层 0.5s 报 `E-NEST-DEPTH`。
  压测抓到并修了两个真问题：`line_of` 的 O(n²) 行号换算（P-08）、深嵌套栈溢出（P-09，64MiB 线程栈 + 128 层上限）。
- **H4 coverage**：按 OQ-U-02 放 1.x；1.0 门 = H0 + 一轮 H1/H2/H3。
- **不搞 10 万随机文件充数**；失败必须最小化 + 回归。计划 `docs/l7/fuzz-stress-plan.md`。

## 🧱 三阶段严格串行（D72，强制）

- **主环顺序**：语言（1.0 + L8 + L9 + **L9.5**）→ 编辑器（**应用+编辑器 UI** U0–U2 + E0–E5）→ Pure（S0–S7）。**D72 主环不变。**
- **Gate 不可越过**：Gate-L 未过不写编辑器/UI/驱动/Pure 实现；**Gate-E 未过不写驱动库/嵌入式 UI/Pure/ISO 启动驱动实现**（只可文档/契约/计划）。
- **Gate-E**：应用+编辑器 UI U0–U2 + E0–E5；应用+编辑器 UI 属于编辑器阶段；Gate-E 内顺序 **U0→U1→U2→E0**；U2 必须含 E0 所需 P0 MU-REQ；E1/E3/E5 所需 P1/P2 MU-REQ 在 Gate-E 内补齐；Gate-E 定义/GE-01..04 不变。
- **Gate-E 后（post-Gate-E；2026-12-19 顺序审查补全，D72 主环不变）**：
  - **Pure 主环**：Gate-S 入口（E1–E7）后，S0/M1 交付含 **B0 启动必需驱动（iso）+ Pure 引导链** → GS-M3 宿主/DriverOps → 运行时 P1 驱动（宿主后）。**B0 不是 Gate-S 入口前置**（避免“无引导链却要 B0、无 B0 却不能开 Pure”的循环）；B0 是 S0/M1 交付/Gate-S 退出前提。
  - **驱动库（core/common/iso/embedded）**：实现全部 post-Gate-E；core/mock→common P0 与 B0 可并行；B0 只需 core/mock + BSP/镜像，不要求 common P0 全量；common/embedded 与 Pure 并行；iso 运行时 P1 在宿主后。
  - **嵌入式 UI（EM）＋ embedded 驱动**：Gate-E 后**非阻塞并行轨道**；目标/BSP 就绪；不依赖 Pure、不阻塞 Gate-S；按 D58 目标顺序 x86 QEMU → Cortex-M → SBC；未就绪不得伪装可用。
  - **系统 UI**：Gate-S 后/P1–P4；**ISO 模式/安装介质**：Gate-S + P4；**驱动/嵌入式/Pure 不提前到 Gate-E 前**。
- **UI 库归属（三仓）**：应用+编辑器 UI=Gate-E；系统 UI=Gate-S 后/P1–P4；嵌入式 UI=post-Gate-E 非阻塞轨道；不再把任何 U0 提前到 Gate-L 前。
- ✅ **已定案（2026-12-19 用户“按你的建议来”，ED-53）**：**Gate-E 的 E5 只验 U2 最小 a11y**（role/name/键盘可达/焦点可见）；**完整 U5 无障碍后置 Gate-E 之后**（U5 依赖 U3/系统侧、Gate-S 后；**不作为 Gate-E 前置**；E5 不得以完整 U5 为前置/不得写成完整无障碍通过）；见 06 §4.3 / EOQ-06-05 / 22 章 ED-53。**跨轨道顺序同 ED-53**：Gate-E 前不写驱动/嵌入式 UI/Pure/ISO B0；Gate-E 后驱动/嵌入式 UI 非阻塞并行；B0=Pure S0/M1 交付、非 Gate-S 入口前置；Gate-E 内 U0→U1→U2→E0。
- **战略转向（ED-54，2026-12-19 用户“改主意”+四问确认）**：**全栈自持+开源开放 → BOMB-01 全栈炸弹 → 野蛮生长**；**保留** MITNC-1.0/不锁定（2026-12-21 起；source-available）、Gate-L→Gate-E→Gate-S 开工前置（**压缩 Gate**：must-pass/自动证据/不增 Gate/不扩面）、ED-53 顺序/E5 最小 a11y、安全红线（不静默错值/数据损坏/可回滚）；**取消** 办公优先/P-O 优先门、先自用再市场、稳定/证据优先作为发射排序/前置、现有 Gate 完备证据/签核体系、P-O→P1–P5 发射前串行；P-O 降为炸弹内办公套件；P1–P5 发射后/并行；**BOMB-01 = Gate-S + 全栈 MVP 后的唯一市场发射门**；**D81/GL-10 仍属 Gate-L must-pass 与安全底线（不静默错值/数据损坏/可回滚），但不作为发射后的额外稳定性/完备证据门槛**；不再以完备证据/完美稳定拖住开工 Gate；**ED-55 修正：BOMB-01 发射必须全栈产品线全部到位、初具雏形且稳定，不带核心/安全缺口发射、不早投/不公开 beta；Gate 压缩只适用开工前置，不适用发射门；清单见 `规划清单\BOMB-01全栈首发清单.md`**；详见 `规划清单\全栈炸弹首发与野蛮生长.md`、22 章 ED-54。
- **语言双版本（ED-56，2026-12-19 用户澄清；用户确认 Man-App/派生/无 GC）**：正式名 **Man-App**；不是重写，在 Man 写完后基于它往应用开发方向修改/派生；内存模型选 RAII/无 GC/显式分配器（性能/安全优先；GC 仅第三方运行时）；**第三方兼容保留但兼容层单独隔离、可选、非 TCB、可卸载，不影响 Pure 系统本身（ED-57）**；**Man System（系统版）** = 当前 Man 1.0/Gate-L，只做系统级（内核/驱动/裸机/OS 服务/系统 UI/嵌入式/驱动库/编辑器宿主）；**Man-App（应用版）** = Man 的另一个版本，专用于 **Pure 系统应用**；同源 edition、独立应用 std/SDK/运行时/ABI/验收，**不并入 Gate-L**；官方应用语言=Man-App；第三方仍可 C ABI/WASM/RZ/VM；**BOMB-01 前 Man-App 必须初具雏形且稳定**；**用户再次确认：BOMB-01 = 全栈产品线全部到位且稳定，不做产品线裁剪、一个不能少；W2/P5/完整 U5/长尾非产品线功能仍放发射后**；**受保护会话/厂商反作弊（ED-58）：无内核反作弊/不兼容 Windows 内核反作弊；厂商适配 Pure Guard SDK；W2/GPU/游戏为 P3/发射后，不改 BOMB-01 must**；**原生应用/`.gm`（ED-59）：`.gm`=Pure 原生可执行文件（应用/游戏；不是 PE/启动镜像）；软件/游戏厂商主动适配原生（Man-App/C ABI/WASM/RZ；Native Game SDK/Protected Session）；W0/W1 仅旧 `.exe`/办公/非竞技；`.gm` 应用平台 BOMB 必须；原生游戏/W2/GPU/反作弊 P3/发射后**；**默认强调色+深浅模式（ED-60，2026-12-19 用户修订）：`#8384FF` = 编辑器与 Pure 的默认强调色（不是主色）；主色/基础色 = 白（浅色默认）；Pure 支持深色/浅色，编辑器适配深色/浅色（两套完整对等主题；默认浅色白主色；可切换/跟随系统）；亮色下强调色仅填充/边框/图标/强调（约 3.1:1 不达 AA 正文），派生前景由 man-ui/系统 UI 校准；用户可切换/覆盖；不硬编码进内核/合成器**；详见 `规划清单\Man-App应用版路线.md`、BOMB 清单 3.11/3.12；不改变 D72/ED-53/ED-55。
- **语言 Gate-L**：1.0 门（P0 清零）+ L8 核心 + L9 核心 + L9.5（Drop/用户泛型/并发/Cap 撤销/包可见性）+ **GL-11 系统级语言补齐（D88：编译期/静态/位域/const 泛型、NLL、系统服务 std/async、真机/性能/验证、调试/测试/工具链、SMP/Cap/FFI/Drop 收口）** + 语言参考手册 + dogfood + 契约生成 + COMMON-01。
- **权威清单**：`C:\Users\20823\Desktop\Man语言开发\规划清单\Man三环Gate清单.md`（GL/GE/GS 编号；当前 Gate-L 未过）。
- **Pure Gate-S**：S0–S7；不再有“S0–S2 可并行原型”。
- **Pure 文档 v2（2026-12-17 更新；2026-12-19 ED-54 校准）**：`Pure系统开发\设计文档\` 总纲 + **01–17**（新增 **13 FS/存储、14 系统CLI与救援控制台、15 L0/L1 冻结与只读映射表、16 应用登记表（AppReg）、17 进程管理器与任务管理器**；索引 `README.md`）；定位=**全栈自持+开源开放（ED-54）+ 能力微内核 + Windows 应用生态兼容（产品目标，不是可选项）**；**BOMB-01 全栈炸弹首发**（**全栈产品线全部开发完、初具雏形且稳定后**；ED-55；不早投/不带病；P-O 已取消，办公降为炸弹内套件；清单 `规划清单\BOMB-01全栈首发清单.md`）；Gate-S 只做内核要塞（GS-M1..M4），个人可用另列 P1–P5（W0 VM/W1 无缝/W2 GPU 直通/日常服务/W3 可选）；**08 章 = 本地 AI 小模型/事件代理（A 轨道）**；**09 章 = 原生应用策略（N 轨道，N0–N4；语言中立、Man 不强制应用）**；**10 章 = 多语言运行时区（MR 轨道，MR0–MR4）**；**11 章 = 第三方兼容与移植（CC 轨道，CC0–CC3；PCK；§3A W 桥接/guest 身份/包标记）**；**12 章 = 用户/会话/权限/Windows-like 桌面（UX 轨道，UX0/UX1 纳入 P4；完全本地、无云；Owner 最高权限；权限可指定；高度可定制；§9A 凭据/权限执行/CLI/guest 身份/AppReg+Task Manager 权限）**；**不写工期**（门/依赖/证据）；语言前置 GL-04c/d、GAP-03/07/17/18/20、23/24 章。
- **Pure 2026-12-17 新硬规则（用户要求；设计稿，未实现）**：**官方 L0/L1 运行期封闭**——任何人（含 Owner/Admin/CLI/救援/Task Manager/AppReg）不得修改；无模块/热补丁/调试写/自修改；**唯一官方变更路径是签名整镜像 A/B 替换/回滚；只读映射表 RO-MAP；不可 waiver**；**用户 2026-12-17 已确认方案 A（保留该唯一签名整镜像更新通道；方案 B 完全禁止更新不采用）**；用户拿源码自行改/构建属**非官方分支**（自签/自担/无官方支持/不能注入官方系统），不是官方运行态修改。**CLI**：普通 CLI 必须登录+权限绑定；**Rescue CLI + Task Manager TUI 是保命路径**（P1 最小/P4 完整；应用/桌面/OOM/服务故障时可用；GUI 依赖显示/合成器；内核 panic/硬件/控制台失效除外）；不得改 L0/L1/AppReg/受保护组件。**AppReg（16 章）**：安装时记录存在才记录的安装/启动/卸载/**受控命令入口/受控 PATH**；**不是 Windows 注册表/通用配置库/COM/全局 DLL PATH**；`pkg`/`appmgr` 事务写；用户可查、应用不能自注册/隐藏；卸载清理；guest 注册表不导入；**用户 2026-12-17 确认：采用受控命令目录/受控 PATH，不做传统环境变量 PATH 自动继承/全局 DLL 搜索**。**Task Manager（17 章）**：`procman`+可信 GUI/TUI；权限/隐私/保护列表/审计；结束≠卸载；不能杀 CLI/救援/受保护组件；**用户 2026-12-17 确认：TUI/Rescue 为保命保证；GUI 依赖显示/合成器；不要求合成器故障时仍弹 GUI（不把图形栈塞内核）**。Gate-S 增补 GS-M2-08..11/GS-M3-11..12；P1 增最小救援 CLI+TUI Task Manager；P4 增完整 CLI/Task Manager/AppReg/FS/用户/W 桥接。详见 Pure 13–17 章、`README.md`、Gate 清单。
- 缺能力回上一环补；不得在下一环用 Rust/C/脚本绕过。

## 🧯 F-4 已撤销（D70，强制）

- **默认所有优化级别检查**：`-O0..-O3/-Os` 的整数 `+ - *` 溢出都 panic；不再默认跟随 `-O` 回绕。
- **`unchecked {}` = 性能承诺**：假设不溢出，溢出=UB（`nsw/nuw`）；**不是 wrap API**。
- **`Wrapping<T>`/`wrapping_*` = 有定义回绕**（1.x）；要 wrap 写它。
- **`--overflow-checks=off`** 只作显式 C-like 构建逃逸，不自动跟随优化级别。
- **实现状态**：**P0-26 已实现（第 127 轮）**：默认所有 `-O` 级别检查；`--overflow-checks=off` 显式回绕；`unchecked {}` 仍发 `nsw/nuw`。回归测试 `overflow_checks_follow_opt_level_and_can_be_overridden`、QEMU `overflow_traps_in_release_builds` / `overflow_wraps_with_explicit_off_in_release`。**注意：`-O2` 基准数字需重新采集**（检查变多）。

## 🎯 1.0 采用边界（D71；D82/D88 校准）

- **当前开发即 1.0；不另设冻结/1.0 后版本**；**1.0 语言本体 = Gate-L 全部内容（D82/D88）**：1.0 验收门 + L8 + L9 + L9.5 + GL-08/09/10/**GL-11** + 手册 + dogfood + 契约生成 + COMMON-01；**L8/L9/L9.5/GL-11 是当前 1.0 必选**。
- **Man 双版本（ED-56）**：**Man System（系统版）**只走系统级（内核/驱动/裸机/OS 系统服务），**1.0 采用承诺**仍只覆盖内核/驱动/裸机；**Man-App（应用版）**专用于 **Pure 系统应用**，同源 edition、独立应用 std/SDK/运行时/验收，不并入 Gate-L；官方应用语言=Man-App；第三方仍可 C ABI/WASM/RZ/VM；应用/UI/通用库生态不承诺在 Man System 内。
- **D88：NLL、`Box`/`HashMap`/完整 std 系统子集、async/事件循环、编译期/静态/位域/const 泛型、真机/性能/独立验证、调试/测试/工具链直接进当前 1.0（GL-11；GAP-28..31）**，不再推到 1.x。
- **非当前/可选/非目标（D102 校准）**：宏/L10、WebView/Electron/脚本、C++ ABI、动态加载、本地 AI A 轨道、GPU/加速器、GAP-26 认证、后-BOMB 长尾；**服务器 GAP-27/产品线/编辑器/嵌入式/Pure/N/MR/CC/UX 等按 D102 纳入 1.0**（不进 Gate-L）。
- **一次性加系统能力规则（D82/D88）**：能补的系统能力直接进当前 1.0；应用/可选不塞进系统核心；若要加应用/UI/宏必须登记 GAP + 单独验收，不混入 Gate-L。
- 对外不写“通用语言/更好的 Rust”；写“能力隔离的裸机/内核/驱动语言（+ 系统服务）”。

## 🧹 提前释放 `drop(v)`（D68，延后 1.x）

- **不是关键字**：形态是内建/标准库函数；不加入 1.0 关键字集。
- **前置**：MIR `Drop`/析构 + `Vec`/`String` 析构 + move 语义。
- **编译器强制 R1–R10（09 §5.4）**：owned T、drop 后不可用、借用拒绝、`Copy` 拒绝、`Cap`/MMIO 拒绝、double drop 拒绝、析构顺序、`Drop` trait、`#[no_alloc]` 的 drop glue 效果、`panic=abort` 不保证 Drop。
  **诊断码（实现时）**：`E-DROP-REF`、`E-USE-AFTER-MOVE`、`E-BORROW-*`、`E-DROP-COPY`、`E-DROP-CAP`、`E-MOVE-*`、`E-NO-ALLOC`。
  13 章注明「以 09 §5.4 为准」；用户性能/用法指南是**非规范**内容（放手册/示例/lint，不做硬错误）。
- **现在**：作用域、`clear`、`shrink_to_fit`、`Option::take`、`unsafe free`；不阻塞 L8/1.0。
- 设计记录：09/13/17/19 的 D68；不要提前写 `release`/`free` 关键字。

## 📚 文档状态源（D69）

- **当前值只认**：`HANDOFF.md` + `status/manifest.json`（HEAD、测试数、诊断码、阶段、门禁）。`README`/`17`/`18`/`21` 只引用，不再各自手写当前数字。
- **21 章是历史证据**：每个数字绑定当轮日期/commit，不是“现在是多少”；不要从 21 章猜当前状态，也不要整章通读；需要查证时按章节索引跳。
- **18 章以 `codes::ALL` 为源**：当前 **100** 条（2026-12-19 主线 R7 新增 `E-ASSERT-FAILED`；此前 99 条：第 158 轮新增 `E-ISR-EXTERN`；第 156 轮新增 `E-CS-EFFECT`；第 154 轮新增 `E-ISR-INDIRECT`；第 151 轮新增 `E-ISR-BLOCKING`/`E-ISR-CS`；第 149 轮 `E-ISR-TARGET`）；旧表 58 条只是历史。
- **并行 AI 的 WIP**：在 `status/manifest.json` / HANDOFF 如实写；不要假装工作树干净，也不要替它提交/回滚。
- **更新规则**：改完代码/文档后同步 status；当前值变化不手动散落到各章。
- **阅读顺序**：`HANDOFF.md` → `status/manifest.json` → 本文件 → `KNOWN_PITFALLS.md` → 对应规范章；21 章按需查证。

## 🔴 跨窗口交接（**新窗口第一件事**）

- **交接文档**：`HANDOFF.md`（本仓库根）—— 现状、纪律、坑、下一步。
- **待修清单**：`C:\Users\20823\Desktop\Man语言开发\规划清单\Man语言-待修清单.md` —— 每轮结束更新；
  修完的删掉；**含停止规则（窗口缓存 > 900M token 就停）**与"每轮自动开始下一轮"的授权。
- **顺序不许跳（D72）**：语言 Gate-L（1.0+L8+L9+L9.5）→ 编辑器 Gate-E（U0–U2+E0–E5）→ Pure Gate-S（S0–S7）；上一环未过不写下一环代码；**开工前置保留，Gate 压缩执行**（ED-54）。
- **战略（ED-54/ED-55/ED-56）**：全栈自持+开源开放 → **全栈产品线全部开发完、初具雏形且稳定后** → **BOMB-01 全栈炸弹** → 野蛮生长；取消办公优先/P-O 优先门、先自用再市场、P-O→P1–P5 发射前串行；**不带病/不早投/不公开 beta**；Gate-L/E/S 开工前置压缩执行，仅开工 Gate 可压缩；BOMB-01 按 `规划清单\BOMB-01全栈首发清单.md` 稳定性/完整性硬门 + **BOMB-CORE 核弹头/引信 1..8**；P-O 并入炸弹；**Man System + Man-App 双版本**；保留 MIT/不锁定、安全红线、ED-53 顺序；见 `规划清单\全栈炸弹首发与野蛮生长.md`、`Man-App应用版路线.md`。

## 每次开工的前三步

1. **读规范**：`C:\Users\20823\Desktop\Man语言开发\设计文档\README.md` + 对应章（旧 `新语言设计路径.md` 已降为历史基线，不再改）
2. **读当前阶段文档**：`docs/` 下对应阶段；对照规范章的"现状差距"一节
3. **跑质量门**：`scripts\check.cmd`，起点必须绿

## 当前进度

```text
L0 文档        ✅ 五份全部完成（docs/l0/）
L1 前置        ✅ 垂直切片设计（docs/l1/slice-design.md）
L1 lexer         ✅ crates/l-frontend（20 条测试）
L1 parser        ✅ 切片可解析（18 条测试）
L1 打印/契约      ✅ dump + 诊断码契约（8 条测试）
L2 类型表        ✅ crates/l-types：TyId + layout_of（15 条测试）
L2 名字解析      ✅ crates/l-hir：AST→HIR + 作用域/库（20 条测试）
L2 类型检查      ✅ crates/l-hir/check.rs：每个表达式带 TyId（20 条测试）
L2 struct 布局    ✅ l-types 名义类型 + clang 交叉验证（21 条测试）
L2 struct 声明    ✅ parser/AST/HIR 打通，可作参数与返回类型（9 条测试）
L2 字段/构造      ✅ p.x 读、Point(1,2) 构造（10 条测试）
L2 赋值/let mut   ✅ 赋值 + 可变性检查（11 条测试）
L2 enum 类型      ✅ 声明 + tag/payload 布局（9 条测试）
L2 match/变体      ✅ 变体构造 + match + 穷尽性检查（16 条测试）
L2 MIR 数据+打印   ✅ crates/l-mir：Place/Rvalue/CFG + --emit=mir 文本（5 条测试）
L2 MIR 降级        ✅ 直线代码 + 控制流（15 条测试）
L2 MIR 验证器      ✅ 独立检查 9 项，含负例（7 条测试）
L2 属性/可见性     ✅ 未知属性报错、#[internal]、#[override] 规则（10 条测试）
L2 完成             ✅ 规划 §11 验收项全部达成
L3 设计             ✅ docs/l3/borrow-design.md
L3 冲突判定         ✅ crates/l-borrow：路径 + 冲突判定（15 条测试）
L3 作用域边界       ✅ StorageDead 配对 + 专用返回槽（3 条测试）
L3 借用遍历         ✅ MIR 上登记/冲突/释放（6 条测试）
L3 Cap 能力         ✅ 不可复制/不可构造，指针宽度（6+2 条测试）
L3 域检查           ✅ #[domain(user)] 禁裸指针解引用/asm（7 条测试）
L3 完成             ✅ 安全分层三件套：借用 + 能力 + 域
L4 设计             ✅ docs/l4/llvm-design.md
L4 类型映射         ✅ crates/l-codegen-llvm：TyId → LLVM 类型（14 条测试）
L4 代码生成         ✅ MIR → IR，10 条测试全部过 llvm-as
L4 驱动 lanc        ✅ --emit-ir/--emit-mir/-o/--run/--freestanding（10 条测试）
L4 freestanding ELF ✅ ld.lld + 链接脚本；readelf 验入口/section/无动态段
L4 内联汇编         ✅ asm! 真实生成，反汇编验证 hlt 在产物里
L4 垂直切片         ✅ **i386 QEMU 启动输出 M**（2 条自动化）；x86_64 见下方 M1–M5
x86_64 引导 M1–M5   ✅ B → BL → **M3 嵌 Man 内核打印 BLM**；M4 `lanc --boot-image` 一条命令；
                    **M5 `--freestanding` 默认就可启动**（`--kernel-only` 只要内核 ELF）
                    9 条 boot 测试（含 QEMU 实跑）；QEMU 测试全部跑 x86_64，不再 i386 冒充
L4 优化一致性       ✅ -O0 与 -O2 行为一致（QEMU 实跑比对）
L4 失败语义         ✅ 除零/取余零/移位越界/MIN÷-1/溢出 全部走 panic
L4 完成             ✅ 规划 §0.3 八项验收全过
L4.5 if/else        ✅ 三块 CFG，QEMU 实测 then/else 两路
L4.5 #[naked]       ✅ LLVM naked 属性，无序言（反汇编验证）
L4.5 asm! 操作数    ✅ in(reg)，IR 里是 "r" 约束
L4.5 数组           ✅ [T;N] + 字面量 + 下标（含传参）
L4.5 引导桩         ✅ _start 是 naked 桩：建栈后 jmp 真正入口
L4.5 无 SSE         ✅ freestanding 加 -mno-sse/-mno-sse2/-mno-mmx
L4.5 完成           ✅ 702 条测试
L5 设计             ✅ docs/l5/driver-sdk-design.md（拆成 L5a/L5b/L5c）
L5a                 ✅ asm 寄存器类 / 输出 / unsafe / .mans 库 / UART 驱动（711 条测试）
L5b 设计            ✅ docs/l5b/interrupts-design.md
L5b-1 指针转型      ✅ ptrtoint/inttoptr（`576443f`）
L5b-2 static mut    ✅ `.bss`/`.data`、`unsafe` 强制（`E-UNSAFE-REQUIRED`）、
                    `#[repr(align(N))]`（`E-ATTR-VALUE`；IDT 16 对齐不再靠运气）
L5b-3 IDT/`lidt`     ✅ Man 内核自建 4096 字节 IDT + 256 门、`lidt`、`sidt` 回读校验；
                    `div` 触发的 #DE 被 `#[interrupt(0)]` 桩接住（QEMU 串口 `BLSD`）
                    **顺手修了 P0**：`*((p as usize) as *mut T) = v` 的写入曾静默落到临时槽
L5 格式化设计       ✅ docs/l5/formatting-design.md（§7.8 拆 A–E）
L5 P0 乘法溢出      ✅ Rvalue::OverflowFlag + smul/umul.with.overflow
L5 asm options      ✅ pure/nomem 去 sideeffect，E-ASM-OPTION
L5 @ 插值阶段 A     ✅ Format/Str 类型 + 语法 + 3 个诊断码（725 条测试）
L5-format D         ✅ `format`/`print`（编译期展开，不建中间 String）+ **浮点格式化**
                    （`f32`/`f64`；最多 6 位小数去尾零 / `|x|≥2^64` 指数 / `NaN`·`inf`；不走 `snprintf`）
                    + **`format_into`**（`&mut [u8]` 无堆 sink，`Result<usize, usize>`）
                    + **`kprint`**（UART sink，x86 freestanding；`Target` 加 `arch`/`freestanding`）
`for` 范围循环     ✅ `for i in a..b`（整数、左闭右开；`continue` 先自增；范围只求值一次；
                    未使用循环变量告警；D62；`crates/lanc/tests/checks.rs`）
`for` 切片遍历     ✅ `for x in xs`（切片/`&[T]`/`&[T;N]`/数组值/`&mut [T;N]`/`Vec<T>`；
                    元素复制；`continue` 先自增；Vec 不消费；D63；`crates/lanc/tests/checks.rs`）
trait/impl         ✅ **trait impl 静态分派已打通（D65，第 112 轮）**：`trait` 方法签名 /
                    `impl Trait for Ty` / 接收者 `self`·`&self`·`&mut self` / `Self` 在 impl 内展开 /
                    **方法调用 `recv.m(args)` 直接调用 impl 方法**；`&mut self` 可用（临时引用按语句
                    释放）；诊断：漏实现/签名不一致/重复 impl/未知 trait/无方法；
                    **固有 `impl Ty` 已支持（第 114 轮，方法调用固有优先）**；
                    **关联函数 `Ty::new(...)` 已支持（第 115 轮，仅结构体）**；
                    **未做**：trait 签名里的 `Self`、泛型 impl、枚举关联函数、`dyn`（D67）；
                    **第 163 轮 P0 修复**：**带接收者 + 额外参数**的方法曾把所有参数当成接收者类型（`fn add(&self, k: i64)` 的 `k` 成 `&Self`；无参方法正常所以漏测）；修 `resolve.rs::build_fn` 消费 `ty_iter` 首项；回归 `checks.rs::methods_with_receiver_and_parameters_are_typed_correctly`（固有 `&self`/`&mut self`/`self` + trait + `&dyn`）；
                    设计 `docs/l9/traits-design.md`
                    注意：字段/方法**自动解引用**（第 113 轮）——`p.x`、`self.r`、`self.m()` 直接可用
`dyn Trait`         ✅ **trait object 已端到端可用（D67，第 116–118 轮）**：`&dyn Trait`/`&mut dyn Trait`
                    （16 字节胖指针 {data, vtable}）；`&x as &dyn Trait`（要求 `impl Trait for T`，
                    否则 `E-CAST-INVALID`）；方法调用经 vtable 槽位动态分派（`&self`/`&mut self`）；
                    对象安全诊断 `E-DYN-NOT-OBJECT-SAFE`；`&dyn` 调 `&mut self` 方法 → `E-TYPE-MISMATCH`；
                    **未做**：`dyn Fn` 与捕获闭包（D64，S3）、trait 签名 `Self`/泛型方法；设计 `docs/l9/dyn-design.md`
`dyn Fn` 语法       🟡 **S3a 语法已落地（D67，第 119 轮）**：`dyn Fn(A, B) -> R` 类型可解析、dump/doc 可打印；
                    语义（闭包值 {code,env} / thunk vtable）显式 `E-UNSUPPORTED`；
                    **S3b-0 类型层（第 120 轮）+ S3b-1 捕获闭包（第 121 轮）已落地**：`TyData::Closure` 布局 {code, env}；
                    `|x| x + n` 捕获外层局部（按值快照、嵌套穿透），`f(1)` 直接调用；
                    **S3c-0（第 122 轮）`dyn Fn` 类型层 + S3c-1（第 123 轮）`&closure as &dyn Fn` 端到端可用**：
                    签名级 vtable + 通用 thunk，捕获闭包可传 `&dyn Fn` 参数并经 vtable 调用；
                    `&fn_ptr as &dyn Fn` 显式拒绝（fn 没有 env）；D67（`dyn Trait`+`dyn Fn`+捕获闭包）**收口**；
                    设计 `docs/l9/dyn-fn-design.md`
L9.5 GL-04a        🟡 **两层落地（第 128–129 轮）**：`TyData::needs_drop` + MIR `Statement::Drop`/`E-MIR-DROP`
                    + codegen drop glue（String→free；Vec<T> 递归逐元素；Array/Tuple/Struct 逆声明序）；
                    **已落地**：`drop(v)` + `E-DROP-*` + `E-USE-AFTER-MOVE`/`E-DOUBLE-DROP` + MIR move 检查 + **函数返回前 + `unsafe`/`unchecked`/`if`/循环体词法块 + `match` arm 临时值逆序隐式 Drop（含 break/continue；pattern binding 仍留到函数末；用户函数按值传参 move）**；**下一层**：Drop trait、泛型 move、panic=abort 规则
GL-08 G8-0         🟡 **第一刀落地（第 130 轮）**：`String::from`/`push_str`/`Vec::push`/`alloc` 的 OOM 从静默空串/丢 push/null 交给安全代码改为 **panic**（有定义失败）；IR 回归 `l-codegen-llvm/tests/oom.rs` 4 条；策略 `docs/l8/oom-policy.md`。**未做**：`try_*`/allocator 注入/`Region`/`PlatformSpec`。
GL-09 地基硬化     🟡 **未过**（2026-12-14 新增）：9 项地基（G9-a..i），**剩余 P0 GAP-03/07/25 不得 waiver（GAP-01/02/18 已关闭）**；计划 `docs/l9.5/gl-09-floor-hardening-plan.md`；GAP-26 可选不进 Gate-L。**第 131 轮**：GAP-18 第一刀（`_start` 先 `cld`、x86_64 裸机 `-mno-red-zone`）；**第 132 轮**：P17-5 `TyData::ALL_KINDS` 25/25 类型矩阵，硬规则 3 达成；**第 133 轮**：GAP-01（P0）安全子集 5 类 UB 反例关闭（返回引用/引用算术/负移位/panic handler/越界），诊断码 87；**第 134 轮**：GAP-02 部分修复（读-写/移走冲突、参数属性默认关，33 例反例集）；**第 138 轮**：GAP-02 关闭（42 例）；**第 141 轮**：GAP-18 关闭（ISR 浮点往返 + FXSAVE 错位修复，`fp_context.rs`）；**第 142 轮**：GAP-03 第一刀（ISR-1/2/3/6 检查 `E-ISR-*` + 原子序 IR/asm 证据，`tests/atomics.rs`）；**第 143 轮**：ISR-7 非原子 `static mut` 检查（`E-ISR-STATIC-MUT`，`#[unsafe(reason)]` 显式豁免）+ QEMU ISR/主上下文共享测试（`isr_shared.rs`，单核）；**第 144 轮**：R-09 原子指针对齐（运行期检查→panic，静态免查；QEMU+IR）；**第 145 轮**：静态 `#[repr(align(N))]` 不得小于自然对齐（`E-ATTR-VALUE`）+ 15 条并发规则负例；**第 146 轮**：`asm!` 默认 `~{memory}`（`pure`/`nomem` 除外；`clobber("memory")` 接受）+ DCE 不删原子/volatile 的 IR 回归；**第 147 轮**：`Send`/`Sync` 自动推导（`l-types` `is_send`/`is_sync`）+ 不可变 `static` 必须 `Sync`（`E-STATIC-NOT-SYNC`）；**第 148 轮**：ISR-9 理由强制（`E-ISR-REASON`）+ 属性叠写 + PIT 异步 IRQ/irqsave/嵌套 ISR QEMU 证据（`isr_async.rs`）；**第 149 轮**：`#[interrupt]` 仅 x86 目标（非 x86 → `E-ISR-TARGET`，修跨目标错发 x86 ISR 桩）；**第 150 轮**：`CriticalSection` 令牌/RAII（`critical_section_enter()`；非 Copy/Send/Sync、析构 `popfq` 恢复先前 IF、可嵌套；QEMU `BLSAFRNQD`）+ `let _x` 局部不再报未使用；**第 151 轮**：`#[blocking]` 属性 + ISR-4 阻塞调用图（`E-ISR-BLOCKING`）+ ISR-8 ISR 内嵌套 CS（`E-ISR-CS`）+ CS 析构不误报分配；诊断码 96，1174 绿；**第 152 轮**：SYN-3 第一刀 `Shared<T>` 令牌门控（`TyData::Shared`；`shared_new`/`shared_read`/`shared_write` 必须 `&CriticalSection`，否则 `E-TYPE-MISMATCH`；v1 标量 T；非 Copy/move；QEMU `shared.rs` 串口 `BLV`；矩阵 25→26/26）；1178 绿、诊断码 96 不变；**第 153 轮**：SYN-2/SYN-3 收口 + GL-04a 补齐——`CriticalSection` 类型可命名（`&CriticalSection` 参数/返回/字段；helper 可持令牌）+ 防伪造（未初始化 `let`/`const`/`static`/返回引用拒绝）；聚合/容器 move 补齐（`[s,s]`/`[cs,cs]`/`H(cs)`/`vec_push` 后源不可再用 → `E-USE-AFTER-MOVE`/`E-DOUBLE-DROP`）；BI-24（24 条内建名）；1180 绿；**第 154 轮**：ISR 调用图内禁止间接调用（fn 指针/`dyn`/闭包）→ 新码 `E-ISR-INDIRECT`（诊断码 97）+ `#[no_alloc]` 拒间接调用（`E-UNSUPPORTED`）；1182 绿；**第 155 轮**：`Shared<T>` 放宽到 Copy 纯数据 T（标量/裸指针/Copy 结构体/数组/元组；整值 volatile load/store；非 Copy/引用/令牌载荷仍 `E-UNSUPPORTED`；QEMU `Pair` `BLV`）；1183 绿；**第 156 轮**：`CriticalSection` 临界区内效果检查（`E-CS-EFFECT`，诊断码 98）：CS 内禁止分配/释放、`print`/`kprint`、`#[blocking]`（含经调用链）、未知外部/间接调用；`drop(cs)` 后解除；1184 绿；**第 157 轮（GAP-07 第一刀）**：`cap_from_mmio`/`cap_mmio_read`/`cap_mmio_write` 进 03/18 内建名 **BI-25**；`lanc audit unsafe` 审计 `cap_from_mmio` 构造点与 `unsafe fn`；Cap 反伪造/反复制（`needs_drop=true` 仅 move 追踪 → `[cap,cap]`/`take(cap);take(cap)`/含 Cap 结构体复制 `E-USE-AFTER-MOVE`；未初始化/`static`/`const`/含 Cap 聚合 `E-UNSUPPORTED`）；1187 绿、诊断码 98 不变；**第 158 轮（GAP-03 收口）**：ISR/`#[no_alloc]` 调静态不可分析外部调用（库函数/无函数体 `extern "C"` 声明）→ 新码 `E-ISR-EXTERN`（诊断码 99）/`E-UNSUPPORTED`；`unknown_external_usage` 不动点；1188 绿；**第 159 轮（GAP-25 第一刀）**：`crates/lanc/tests/conformance.rs` 常驻 4 测试——语义 conformance 27 例 × `-O0/-O2`、Man↔C 差分 smoke 6 例、IR/MIR 确定性、7 target IR smoke；计划 `docs/l9.5/gap-25-compiler-correctness-plan.md`；1192 绿、诊断码 99 不变；**第 160 轮（GAP-25 第二刀）**：正例 32 例 × 五档（`-O0/-O1/-O2/-O3/-Os`）+ 负例 23 例预期诊断码 + 宿主 exe 可复现（Windows `-Wl,/Brepro`；两次构建逐字节相同）；1194 绿、诊断码 99 不变；**第 161 轮（P0 修复）**：数组运行期越界检查在地点/操作数路径被绕过（`return a[i]`/`a[i]=v`/`g(a[i])` 静默越界）→ `try_place` 数组 Index 补 `check_array_bounds`；QEMU 3 内核 + MIR 3 路径回归；GAP-01 关闭后补漏 / GAP-25 错编译回归首例；1196 绿、诊断码 99 不变；**第 162 轮（待修清单推进）**：`dist/package.sh` Linux 实测 28/28（修 `bin/lanc` 可执行位；含 install/uninstall 全链路）；`lanc dap` 标量局部变量/参数（`-g` `DILocalVariable`+`dbg.declare` → `DW_OP_fbreg`；DAP Locals；端到端 a=3,b=4,c=7 → next → d=14；GAP-24 部分）；L7d 剩余核对闭环；1201 绿、诊断码 99 不变。**第 163 轮（GAP-25 第四刀）**：错编译探针集 5 测试 + conformance 39/34 + freestanding ELF 可复现 + `-g` 不可复现定位 + 2 个 P0 修复（带参方法类型、bool 变量插值）；1210 绿。**第 164 轮（GAP-25 第五刀）**：conformance 100/111（≥200 达标）+ 探针 7 测试（P0-20/21）+ 2 个 P0 修复（f32↔f64 `as` 非法 bitcast、重复结构体字段未拒绝）；1217 绿、诊断码 99 不变。**第 165 轮（GAP-25 第六刀）**：Windows 宿主 `-g` 可复现（`/debug:none` + `/debug:dwarf`，不产 PDB、保留 DWARF；`-O0`/`-O2` 两次构建逐字节相同）；1218 绿、诊断码 99 不变。**第 166 轮（GAP-25 第七刀）**：证据脚本 `scripts/conformance-report.ps1` + `docs/l9.5/conformance-report.json`（12 tests / 100 正 + 111 负 / 探针 7）、H2 stdout 差分 2 例、跨目标 `-O0..-O3/-Os` 五档；1219 绿、诊断码 99 不变。**第 167 轮（GAP-25 第八刀）**：目标机 QEMU 运行（aarch64/riscv64/riscv32 × `-O0/-O2`，6 次串口计算断言；证据报告 `target_runs=6`；13 tests）；1220 绿、诊断码 99 不变。**第 168 轮（GAP-25 第九刀）**：失败最小化归档（`crates/lanc/tests/regressions/` 10 例 + `miscompile_probes.rs::minimized_regression_archive_stays_fixed`；探针 8 测试；`regression_cases=10`）；并行 `9a65479` 修 `@{}` 尾随 token P0（+3 测试）；1224 绿、诊断码 99 不变。**第 169 轮（GAP-25 第十刀）**：机器可读文法 `docs/spec/man-grammar.ebnf`（64 规则）+ 判定规则 `docs/spec/grammar-decisions.json`（12 条/11 优先级）+ `grammar_contract.rs` 2 测试；1226 绿、诊断码 99 不变。**第 170 轮（GAP-25 第十一刀）**：26 条 parser 代表样本 `docs/spec/grammar-samples.json` + 05 §4.1.1 回填 + extern 声明返回类型修复 + `grammar_contract.rs` 4 测试；1228 绿、诊断码 99 不变。**第 171 轮（GAP-25 第十二刀）**：conformance 系统分组（9 类 / 211 例 / `min_total` 全过；`docs/l9.5/conformance-groups.json`；报告聚合校验）；1228 绿、诊断码 99 不变。**第 172 轮（GAP-25 第十三刀）**：Linux/ELF 目标产物 clean rebuild 可复现 + Alpine quick smoke（`scripts/linux-elf-repro.ps1` / `docs/l9.5/linux-elf-repro.json`）；1228 绿、诊断码 99 不变。**第 173 轮（D75 手动释放出口）**：`vec_free`/`string_free` 必须 `unsafe`（安全上下文 `E-UNSAFE-REQUIRED`；回归 `free_builtins_require_unsafe`）；1229 绿、诊断码 99 不变。**第 174 轮（DAP `evaluate` 部分）**：当前帧标量变量/参数名 + 整数/布尔字面量（未知/表达式/聚合失败）；1230 绿、诊断码 99 不变。**第 175 轮（DAP `stopOnEntry` RSP 边界）**：入口断点改停 prologue 后第一条语句（RSP 已调整）；1231 绿、诊断码 99 不变。**第 176 轮（DAP `evaluate` 标量表达式）**：整数/bool 运算/比较/逻辑/括号/短路（观察用）；1232 绿、诊断码 99 不变。**第 177 轮（DAP 指针局部变量）**：`T *`/`void *` 地址显示（不解引用）；1234 绿、诊断码 99 不变。**第 178 轮（DAP 结构体局部变量摘要）**：`Point { x: 1, y: 2 }` 摘要（不展开）；1236 绿、诊断码 99 不变。**第 179 轮（DAP 结构体子字段展开）**：Locals 结构体 `variablesReference` → 字段值（嵌套结构体递归）；1236 绿、诊断码 99 不变。**第 180 轮（DAP `String`/`Vec` 元数据聚合）**：`ptr/len/cap` 摘要与字段展开（不读内容/元素）；1237 绿、诊断码 99 不变。**第 181 轮（DAP `String` 内容显示）**：`String`/`str`/`&str` 读 `ptr+len`（≤4096 字节，转义）；Vec 仍元数据；1237 绿、诊断码 99 不变。**第 182 轮（DAP `Vec<T>` 元素值）**：前 8 个标量/指针元素 `elems: [1, 2]`（聚合元素只元数据）；1237 绿、诊断码 99 不变。**目标第 10/10 轮（2026-12-16 收口审计）**：项目 40/40 额度用尽；自动轮次停止；见 `docs/l9.5/final-audit-2026-12-16.md`。**第 183 轮（用户“继续”，续期 40→50）**：固定数组 `[T; N]` ≤32 摘要 + 字段展开；1238 绿、诊断码 99 不变。**第 184 轮**：切片 `&[i64]` 前 8 个标量/指针元素 + `&str` 参数内容；1240 绿、诊断码 99 不变。**第 185 轮**：单位变体枚举 `Color::Green`（带载荷枚举暂不发）；1242 绿、诊断码 99 不变。**第 186 轮**：`evaluate` 成员/下标路径 `p.x`/`a[1]`/`v.len`；1244 绿、诊断码 99 不变。**第 187 轮**：`lanc test` MVP（`#[test]`；单文件逐个编译/运行；无断言宏/过滤/并行）；1249 绿、诊断码 99 不变。**第 188 轮**：DAP >32 固定数组（前 32 字段 + `... (N total)`；`.len` 真实；`a[≥32]` 明确报错）；1250 绿、诊断码 99 不变。**第 189 轮**：修复每轮 3 个 `a.out` 孤儿根因（trap 测试只 kill `lanc` 未杀子进程 → `spawn_run` + `kill_process_tree` 整树清理；门后孤儿 0）；1250 绿、诊断码 99 不变。**第 190 轮**：`lanc test --list/--filter/--exact`（列名不编译；未匹配报错）；1252 绿、诊断码 99 不变。**第 191 轮**：DAP 带载荷枚举变体名 `Msg::Move`（payload 字段/值不显示）；1253 绿、诊断码 99 不变。**第 192 轮**：50 轮额度收口审计（代码未改，基线 `528f580`；`docs/l9.5/final-audit-2026-12-16-50.md`）；**50 轮额度用尽，自动轮次停止；需用户续期后从第 193 轮继续**；1253 绿、诊断码 99 不变。**第 193 轮**：续期 50→60；`assert(cond)` 内建（BI-26；假→panic；`#[test]` 可用）；1255 绿、诊断码 99 不变。**第 194 轮**：CI 实跑（Actions 一直跑但 482 次全在 checkout 失败→SHA-256+checkout v4；改 v6.0.3；Ubuntu 绿；Windows doctor+DAP 仍红，换 LLVM 23.1.3 未解决，根因未完全定位；诊断 run 49780507618 验证中；release 成功更新 dev-latest Linux full 但有 LLVM 版本 caveat；CI 未全绿）；代码未改，1255 绿、诊断码 99 不变。**第 195 轮**：CI 矩阵首次全绿（诊断 choco LLVM 缺 llvm-as/llvm-dwarfdump → 完整 LLVM 23.1.7 tar.xz；run 49785271602：Windows Tests 1255 项全过 + Ubuntu 绿；release 有 LLVM caveat）；1255 绿、诊断码 99 不变。**第 196 轮**：Rust 固定 1.100.1；release 完整 LLVM 23.1.7 + 干净 env 严格 Sanity（doctor 0 errors/0 warnings、--version/manifest=23.1.7；去 || true）成功；修 package-full 三 bug（LANC 相对→缺 mans.lock→D12；manifest.llvm sed；man-env source 根）；run 49790009685 success；dev-latest Linux full 173,486,103 B；1255 绿、诊断码 99 不变。**第 197 轮**：DAP 带载荷枚举 payload 显示/展开/求值（`Enum::Variant` 合成结构体 + retainedTypes；`Msg::Move(9)`/`Shape::Line(3, 4)`/结构体 payload；`m.0`/`m[0]`）；dap 13→14、全仓 1255→**1256**；诊断码 99 不变。**第 198 轮**：`lanc test` `--jobs` 并行/失败时 stdout+stderr/多文件与目录递归发现；test_cmd 6→8、全仓 1256→**1258**；诊断码 99 不变。**第 199 轮**：DAP 结构体字段枚举/`Vec<Enum>` 元素/枚举 DIE 真实大小；修抽查 P1：DAP 非 ASCII evaluate 不再 panic、`lanc test` Unix 退出码 256 归一为 1；dap 15→16、test_cmd 8→9、全仓 **1261**；诊断码 99 不变。**第 200 轮**：`lanc test --timeout`（默认 60s；0=不限；超时 kill+wait 回收、`FAILED (超时 Ns)`）；P2 panic handler 挂死兜底；test_cmd 9→10、全仓 **1262**；诊断码 99 不变。**第 201 轮**：DAP `Vec<结构体>`/`Vec<String>` 元素与下标（`elems: [Point { x: 1, y: 2 }, ...]`、`elems: ["hi", "yo"]`；`pts[0]`/`names[1]`）；dap 16→17、全仓 **1263**；诊断码 99 不变。**第 202 轮（60/60 收口）**：显式 `&[T;N] as &[T]`/`&mut [T;N] as &mut [T]` 切片强转（`SliceFromArray`；修非法 bitcast）+ 胖引用强转 `E-CAST-INVALID` + DAP 结构体字段切片；checks +2、dap 17→18、全仓 **1266**；诊断码 99 不变；60 轮审计 `docs/l9.5/final-audit-2026-12-17-60.md`。**第 203 轮（续期 60→70；项目 61/70）**：`assert_eq(a,b)` 内建 BI-27（同类型标量；相等通过、不等 panic；类型不一致 `E-TYPE-MISMATCH`/非标量 `E-UNSUPPORTED`）；03 章 BI-27、18 章 27、手册附录 C；checks +1、test_cmd 11、全仓 **1268**；诊断码 99 不变。**第 204 轮**：DAP 展开 `Vec`/`&[T]` 引用时追加前 8 个元素子项 `[0]`…（结构体/String 带子 ref 可展开；标量/枚举只值）；dap 18→19、全仓 **1269**；诊断码 99 不变。**第 205 轮**：DAP 结构体/数组字段与 `Vec<Enum>` 元素的枚举 payload 子 ref（`Holder.msg`→`0`=7；`Vec<Msg>[0]`→`0`=9；unit 无子 ref）；dap 19→20、全仓 **1270**；诊断码 99 不变。**第 206 轮**：DAP `evaluate` 枚举 payload 子路径（`h.msg.0`/`h.msg[0]`=7；`msgs[0].0`/`msgs[0][0]`=9；unit/越界报错）；dap 20→21、全仓 **1271**；诊断码 99 不变。**第 207 轮**：显式 `&String`/`&mut String as &str` unsizing（读 ptr/len，不分配；`StrFromString` HIR/MIR；`&mut str`/`&i64 as &str` 报 `E-CAST-INVALID`）；checks 320+1 ignored、全仓 **1272**；诊断码 99 不变。**第 208 轮**：`==`/`!=` 类型收紧（只允许标量/裸指针/引用/函数指针；聚合/字符串/枚举/切片 `E-TYPE-MISMATCH`，修 `Point == Point` → 非法 `icmp` IR；OQ-22 按禁止关闭）；checks 321+1 ignored、全仓 **1273**；诊断码 99 不变。**第 209 轮**：DAP 嵌套 `Vec<Vec<T>>`/`Vec<Struct>`（元素类型递归发 DIE + retainedTypes 保留全部结构类型；`outer[0][1]`/`outer[1].len`/`pts[0].x`；dap 22、全仓 **1274**）；诊断码 99 不变。**第 210 轮**：实参隐式 `&String`/`&mut String`→`&str`（函数/关联函数/静态方法/`dyn` 方法；`strlen(&s)`/`S::one(&s)`/`o.measure(&s)`/`&mut m`；顺带修关联函数切片强转顺序）；checks 322+1 ignored、全仓 **1275**；诊断码 99 不变。**第 211 轮**：`lanc test` 自动注入退出型 `#[panic_handler]`（无 handler 时 `extern "C" fn exit` + `exit(9); loop { }`；`assert_eq` 失败立即 `FAILED (exit 9)`；已有 handler 不覆盖）；test_cmd 12、全仓 **1276**；诊断码 99 不变。**第 212 轮（70 轮额度最后一轮）**：构造器字段隐式 `&String`/`&mut String`→`&str`（结构体/枚举/prelude 变体；`Holder(&s)`/`E::Name(&s)`/`Result::Ok(&s)`；与函数实参一致）；checks 323+1 ignored、全仓 **1277**；诊断码 99 不变；**70 轮额度用尽 → 自动轮次停止；需用户续期后从第 213 轮继续**；70 轮审计 `docs/l9.5/final-audit-2026-12-17-70.md`。**第 213 轮（续期 70→80 首轮）**：内建 `&str` 形参隐式 `&String`/`&mut String`→`&str`（`string_from`/`string_push_str`/`string_eq_str`/`str_eq`）；checks 324+1 ignored、全仓 **1278**；诊断码 99 不变；**用户 2026-12-17 指示“本轮结束后先暂停” → 自动轮次暂停；继续后从第 214 轮继续**。**第 214 轮**：数组字面量按期望 `[T;N]` 定元素 + 隐式 `&String`/`&mut String`→`&str`（`let a: [&str;2]=[&s,&t]`、`[&mut u,&s]`；`total(a)`=7、`b[0].len`=3 → 10）；checks 325+1 ignored、全仓 **1279**；诊断码 99 不变。**第 215 轮**：`Vec<&str>` 元素实参隐式 `&String`/`&mut String`→`&str`（`vec_push(v,&s)`、`vec_set(v,0,&mut u)`；`n=2`、`for x in v` 总长 5 → 25）；checks 326+1 ignored、全仓 **1280**；诊断码 99 不变。**第 216 轮**：DAP `evaluate *p` 标量指针解引用（`*const i64` → 7；`*x` 非指针、`*pp` 聚合 `void *` 明确报错；`p` 仍 `0x…`）；dap 23、全仓 **1281**；诊断码 99 不变；元组字面量语法不存在（仅类型/内部闭包 env）。**第 217 轮**：DAP `Vec<&str>`/`Vec<&[T]>` 元素与类型名（`&str`/`&[T]` 不再写 `str *`/`T *`；`elems: ["hi", "yo"]`、`&[i64] { ..., elems: [1, 2, 3] }`；dap 24、全仓 **1282**）；诊断码 99 不变；**用户 2026-12-17 指示“本轮结束先暂停” → 自动轮次暂停；继续后从第 218 轮继续**。**第 218 轮**：`lanc test --shuffle[=<种子>]`（SplitMix64+Fisher–Yates 确定性洗牌；打印 `shuffle seed`；`--list` 不打乱；坏种子 exit 2）；test_cmd 13、全仓 **1283**；诊断码 99 不变。**第 219 轮**：`assert_eq` 失败先打印 `assert_eq 失败: left = …, right = …` 再 panic（host；i64/bool/f64/u8/char 码位十进制；相等不打印；freestanding 不打印）；test_cmd 14、全仓 **1284**；诊断码 99 不变。**第 220 轮**：DAP `Vec<&String>`/`Vec<&Point>`/`Vec<&Enum>` 元素解引用（`Vec<String *>` `elems: ["hi", "yo"]`、`[Point { x: 3, y: 4 }]`、`[Msg::Move(9)]`；`vp[0].x`/`vm[0].0`）；dap 25、全仓 **1285**；修复首次 CI Linux `E0425`（helper 加 `#[cfg(windows)]`；`check.ps1` 增 Linux musl 交叉 check、必须保 BOM；`KNOWN_PITFALLS.md` P-15）；诊断码 99 不变。**第 221 轮**：聚合/枚举/String/Vec pointee 指针真实 DWARF baseType（`*pp`=`Point { x: 3, y: 4 }`、`*mp`=`Msg::Move(9)`、`*sp`=`"hi"`；自引用 `Node.next` 回退 `void *`）；dap 26、checks 327、全仓 **1287**；诊断码 99 不变；**用户 2026-12-17 指示“本轮结束后先暂停” → 本轮收口后自动轮次暂停；恢复后从第 222 轮（项目 80/80；目标 10/10；额度最后一轮）**。**第 222 轮（项目 80/80 额度用尽；auto stop）**：自引用/互递归结构体指针真实 DIE（`Node.next`=`Node *`，前向引用；partial 结构体）+ DAP `*<路径>`（`*h.p`/`*node.next`）；dap 27、全仓 **1288**；Defender 误报 `a.out`（P-16）；80 轮审计 `docs/l9.5/final-audit-2026-12-18-80.md`；**需用户续期后从第 223 轮继续**。**第 223 轮（续期 80→90；项目 81/90；目标 1/10）**：`Vec<T>` 下标 `v[i]`/`v[i] = x`（仅 Copy 元素；下标须 `usize`；越界 trap；读不搬走 Vec；非 Copy 元素 `E-UNSUPPORTED`）；checks 329、全仓 **1290**；诊断码 99 不变。**第 224 轮（项目 82/90；目标 2/10）**：`&Vec<T>`/`&mut Vec<T>` 下标（`&Vec` 读、`&mut Vec` 读/写；同规则；`&Vec` 写 `E-ASSIGN-IMMUTABLE`）；checks 330、全仓 **1291**；诊断码 99 不变。**第 225 轮（项目 83/90；目标 3/10）**：`Vec` 非 Copy 元素所有权安全修复（`vec_get` 双 free 改进程拒绝；`vec_set` 先析构旧值；`vec_clear`/`vec_free` 非 Copy 拒绝；`vec_pop` move 可用）；checks 331、全仓 **1292**；诊断码 99 不变；**用户 2026-12-18 指示“本轮结束后先暂停” → 自动轮次暂停；恢复后从第 226 轮（项目 84/90；目标 4/10）开始**。**第 226 轮（恢复后首轮；项目 84/90；目标 4/10）**：`vec_clear`/`vec_free` 对 owned 元素逐个析构（MIR 携带元素类型；`drop_elems` helper；clear 可复用、free 后不双析构；`vec_get` 非 Copy 仍拒绝）；checks 332、全仓 **1293**；诊断码 99 不变。**第 227 轮（项目 85/90；目标 5/10）**：`vec_insert`/`vec_remove`（`0<=idx<=len`/`idx<len`；memmove 移位；owned move 安全；越界 trap；CS 内 insert 分配检查）；checks 334、全仓 **1295**；诊断码 99 不变。**第 228 轮（项目 86/90；目标 6/10）**：DAP 指针的指针 `**pp`（DWARF 指针链 `i64 *`→`i64 **`；`evaluate` 连续 `*` 前缀逐层解引用 1..=8 层）；dap 28、checks 335、全仓 **1297**；诊断码 99 不变。**第 229 轮（项目 87/90；目标 7/10）**：GAP-25 conformance 扩面到 226 例（+8 正例 Vec 下标/`&Vec`/insert-remove/增长/clear-free/set/强转 × 五优化级；+7 负例 owned/CS/move；分组 226/226；全仓测试数 1297 不变）；诊断码 99 不变。**第 230 轮（项目 88/90；目标 8/10）**：`assert`/`assert_eq` 自定义消息（`assert(cond, msg)`/`assert_eq(a, b, msg)`；host 失败先打印再 panic；`&String` 隐式转 `&str`；checks 336、test_cmd 15、全仓 **1299**）；诊断码 99 不变。**第 231 轮（项目 89/90；目标 9/10）**：DAP 复合指针表达式（`(*pp).x` 括号解引用接成员；`*p + 1` 解引用值参与整数/bool 表达式；`p.x`/`h.p.x`/`*h.p.x` 路径指针自动解一层；dap 29、全仓 **1300**）；诊断码 99 不变。**第 232 轮（项目 90/90；目标 10/10 = 额度用尽；`&mut String as &mut str`）**：`&mut str` 目标（显式与 `&mut str` 形参实参；`&String` 仍拒；只读视图）；checks 337、全仓 **1301**；诊断码 99 不变；**自动轮次停止，需用户续期（→100）**；90 轮审计 `docs/l9.5/final-audit-2026-12-18-90.md`。**第 233 轮（续期 90→100；项目 91/100；目标 1/10）**：`assert_ne(a, b[, msg])`（BI-28；同类型标量相等走 panic；host 失败打印两侧值/自定义消息；`&String` 隐式转）；checks 338、test_cmd 16、全仓 **1303**；诊断码 99 不变；自动轮次运行中（剩 9 轮：234–242）。**第 234 轮（项目 92/100；目标 2/10）**：`vec_capacity`/`vec_reserve`/`vec_shrink_to_fit`（读 cap；按需倍增/溢出 panic/够用不分配；缩到 cap==len、len==0 释放；CS 效果；owned/Copy 安全）；checks 339、全仓 **1304**；诊断码 99 不变；自动轮次运行中（剩 8 轮：235–242）。**第 235 轮（项目 93/100；目标 3/10）**：DAP 复合指针算术（`(*pp).x + 1`/`(*pp).x * 2 + 1`/`(*pp).x + *q`、`*p + *q`/`*p * *q`/`*p == *q`；非标量/非指针/更深混合明确报错；`*p.f()` 未做）；dap 30、全仓 **1305**；诊断码 99 不变；自动轮次运行中（剩 7 轮：236–242）。**第 236 轮（项目 94/100；目标 4/10）**：`vec_with_capacity(n)`（预分配容量；T 由期望类型决定；n==0 不分配；溢出/OOM panic；CS 效果）；checks 340、全仓 **1306**；诊断码 99 不变；自动轮次运行中（剩 6 轮：237–242）。**第 237 轮（项目 95/100；目标 5/10）**：`v[a..b]` Vec 切片（`&[T]` 视图；仅 Copy 元素；`a<=b<=len` 否则 trap；`&Vec`/数组/切片切片未做）+ 借用补强（Vec 内建读写检查；`for` 迭代器 `<for-iter>`；切片共享借用事实）；EBNF `Postfix` + 05 §4.1.1；checks 341、全仓 **1307**；诊断码 99 不变；自动轮次运行中（剩 5 轮：238–242）。**第 238 轮（项目 96/100；目标 6/10）**：DAP `Vec<*const T>`/`Vec<&T>`/`&[*const T]`（标量 pointee）元素自动解引用（空指针地址/读失败 `?`；Locals `[i]` 一致；`evaluate v[0]` 仍指针）；dap 31、全仓 **1308**；诊断码 99 不变；自动轮次运行中（剩 4 轮：239–242）。**第 239 轮（项目 97/100；目标 7/10）**：`&str`/`&mut str` 内容 `==`/`!=`（复用 `@__man_str_eq`；`!=` 取反）；`&[T]`/`&dyn` 胖引用 `==` → `E-TYPE-MISMATCH`（不再对 16 字节胖指针发非法 `icmp`）；薄引用仍地址比较；`String`/聚合仍拒绝（OQ-22）；checks 342、全仓 **1309**；诊断码 99 不变；自动轮次运行中（剩 3 轮：240–242）。**第 240 轮（项目 98/100；目标 8/10）**：`assert_eq`/`assert_ne` 支持 `&str`/`&mut str` 内容断言（`&String` 两侧隐式转 `&str`；`&String`+`&str` 混用仍错）；失败消息字符串两侧值带引号（`left = "hi", right = "yo"`）；`String` 值/聚合仍拒绝；checks 343、test_cmd 17、全仓 **1311**；诊断码 99 不变；自动轮次运行中（剩 2 轮：241–242）。**第 241 轮（项目 99/100；目标 9/10）**：`&Vec`/`&mut Vec`/`&&Vec` 引用链切片与 `&&Vec` 下标（逐层 `Deref` 到 `Vec`；`r[a..b]`/`rm[a..b]`/`rr[a..b]`/`rr[1]`；借用仍词法——切片活着时改 `v`/经 `rm` 写/`&&Vec` 下标+push 均 `E-BORROW-CONFLICT`；数组/`&[T]` 再切片未做）；checks 344、全仓 **1312**；诊断码 99 不变；自动轮次运行中（剩 1 轮：242 = 100 轮收口审计）。**第 242 轮（项目 100/100；目标 10/10；额度用尽 → 自动轮次停止）**：100 轮收口审计（纯审计/文档，无代码改动）——`docs/l9.5/final-audit-2026-12-18-100.md`；代码基线维持第 241 轮 `6006a7c`（1312 绿 / 707.6s / 门后孤儿 0；CI `50302320600` success；release `50302320690` success / dev-latest 173,552,901 B）；91–100 轮测试 1301→1312；**Gate-L 未过、无发布、P0 GAP-03/07/25 未清零；需用户再次续期（如 →110）后从第 243 轮继续**。**第 243 轮（续期 100→130 首轮；项目 101/130；目标 1/30）**：数组 `[T;N]`/`&[T;N]`/`&[T]`/`&mut [T]` 切片与再切片（`SliceBase::Array/Slice` + `__man_arr_slice`/`__man_slice_slice` helpers；仅 Copy；`a<=b<=len` 否则 trap；借用仍词法）+ DCE 读基修复（`mark_place_read`；数组字面量不再被误删）；checks 345、全仓 **1313**；诊断码 99 不变；自动轮次运行中（剩 29 轮：244–272）。**第 244 轮（项目 102/130；目标 2/30）**：`&str`/`&mut str`/`&&str` 切片 `s[a..b]`（字节偏移；`a<=b<=len` 且 a/b 须 UTF-8 字符边界，否则 panic；`SliceBase::Str` + `__man_str_slice` helper；字面量直接切须先绑定局部；`String` 基 `E-TYPE-MISMATCH`；`&mut str` 切片活着时重赋值 `r` 报 `E-BORROW-CONFLICT`）；checks 346、全仓 **1314**；诊断码 99 不变；自动轮次运行中（剩 28 轮：245–272）。**第 245 轮（项目 103/130；目标 3/30）**：`vec_try_reserve(v, additional) -> bool`（尝试扩容：成功 true；`len+additional` 溢出/倍增溢出/字节溢出/`malloc` null → false 不 panic、Vec 不变；`@__man_vec_try_reserve` helper；`v` 须可变地点；CS `E-CS-EFFECT`；`#[no_alloc]`/ISR 视为分配；`vec_reserve` 仍 panic）；checks 347、全仓 **1315**；诊断码 99 不变；自动轮次运行中（剩 27 轮：246–272）。**第 246 轮（项目 104/130；目标 4/30）**：`&str`/`&mut str` 排序比较 `<`/`<=`/`>`/`>=`（按内容字节字典序；`@__man_str_cmp` → -1/0/1；全同比长度；`String`/`&[T]`/结构体/`char` 拒绝；`&str` 与 `&mut str` 混合仍 `E-TYPE-MISMATCH`）；checks 348、全仓 **1316**；诊断码 99 不变；自动轮次运行中（剩 26 轮：247–272）。**第 247 轮（项目 105/130；目标 5/30）**：`@{}` 插值接受 `&str`/`&mut str`（变量/切片/表达式；`print`/`format`/`format_into`/`kprint` 共用 `FormatPart::Str`；`@name` 对 `&str` 局部也可用；`String`/`&String`/`&[T]`/`&&str`/`char` 仍 `E-FORMAT-TYPE`）；checks 349、全仓 **1317**；诊断码 99 不变；自动轮次运行中（剩 25 轮：248–272）。**第 248 轮（项目 106/130；目标 6/30）**：`char` 排序比较（`<`/`<=`/`>`/`>=` 按 Unicode 码点无符号；`bool` 仍拒绝；`char` 与整数/`&str` 混用“比较两侧”）+ `lanc test --fail-fast`（首个失败后不启动新测试；未启动 `skipped (fail-fast)`；摘要含 skipped；`--jobs 1` 严格停；无 fail-fast/全通过/`--list` 不变）；checks 350、test_cmd 18、全仓 **1319**；诊断码 99 不变；自动轮次运行中（剩 24 轮：249–272）。**第 249 轮（项目 107/130；目标 7/30）**：DAP `evaluate` 链式解引用表达式（`(*p + 1)`、`*p + 1 + *q`、`*p + 2 * 3`、`*p + (*pp).x`；`expand_dap_derefs` 先求成标量常量再交既有标量表达式求值器）；dap 32、全仓 **1320**；诊断码 99 不变；自动轮次运行中（剩 23 轮：250–272）。**第 250 轮（项目 108/130；目标 8/30）**：`String` 直接切片 `s[a..b]`→`&str`（`String`/`&String`/`&mut String` 基；UTF-8 边界/越界 trap；读借用 String）+ 两处借用洞修复（`string_push_str` 写地点检查；`(&s) as &str` 借用事实沿 `StrFromString`/引用 `Cast` 传播）；checks 351、全仓 **1321**；诊断码 99 不变；自动轮次运行中（剩 22 轮：251–272）。**第 251 轮（项目 109/130；目标 9/30）**：`&mut [T]` 可变切片视图（`&mut a[1..3]`/`&mut v[1..4]`/`&mut r[1..3]` → `&mut [T]`，写穿；独占借用；`&a[a..b]`≡`a[a..b]`；非可变基 `E-ASSIGN-IMMUTABLE`；`&str`/`String` 只读）；checks 352、全仓 **1322**；诊断码 99 不变；自动轮次运行中（剩 21 轮：252–272）。**第 252 轮（项目 110/130；目标 10/30）**：`String` 容量/清空内建（`string_capacity`/`string_reserve`/`string_try_reserve`/`string_clear`；溢出/OOM panic vs try 返回 false；写地点借用检查；reserve/try_reserve 计入可能分配）；checks 353、全仓 **1323**；诊断码 99 不变；自动轮次运行中（剩 20 轮：253–272）。**第 253 轮（项目 111/130；目标 11/30）**：`String` 字符/截断/缩容内建（`string_push_char` UTF-8 编码追加、`string_truncate` 越界/非 UTF-8 边界 panic、`string_shrink_to_fit` 缩容/空串释放）；checks 354、全仓 **1324**；诊断码 99 不变；自动轮次运行中（剩 19 轮：254–272）。**第 254 轮（项目 112/130；目标 12/30）**：DAP `evaluate` 浮点表达式（浮点字面量/局部、指针解引用浮点 `*fp + 1.5`/`*fp + *fp`、整数-浮点混合观察求值、浮点比较；除零/取余零/非数字逻辑报错；统一 f64 显示）；dap 32→33、bin 单测 54→55、全仓 1324→**1326**；诊断码 99 不变；自动轮次运行中（剩 18 轮：255–272）。**第 255 轮（项目 113/130；目标 13/30）**：`str` 谓词/查找内建（`str_contains`/`str_starts_with`/`str_ends_with` bool、`str_find` i64 字节下标；只读；`&String`/`&mut String` 隐式转 `&str`；按需 helper）；checks 354→355、全仓 1326→**1327**；诊断码 99 不变；自动轮次运行中（剩 17 轮：256–272）。**第 256 轮（项目 114/130；目标 14/30）**：`match` 字面量模式（整数/负数/无后缀落位、`bool`、`char`；必须 `_` 兜底；类型/范围/枚举互斥；`SwitchInt` 降级；枚举 match 不变）；checks 355→356、全仓 1327→**1328**；诊断码 99 不变；自动轮次运行中（剩 16 轮：257–272）。**第 257 轮（项目 115/130；目标 15/30）**：`String` 编辑内建（`string_pop`/`string_remove` → char、`string_insert`；UTF-8 字符边界、字节下标 usize；空串/越界/续字节 panic；insert 可分配；写 String 地点借用检查）；checks 356→357、全仓 1328→**1329**；诊断码 99 不变；自动轮次运行中（剩 15 轮：258–272）。**第 258 轮（项目 116/130；目标 16/30）**：`Vec` 原地编辑内建（`vec_reverse` 任意 T 原地反转；`vec_drain(v,start,end)` 移除区间+owned 析构+左移；`vec_truncate(v,new_len)` 截断+析构；越界 panic；不分配；写 Vec 地点借用检查）；checks 357→358、全仓 1329→**1330**；诊断码 99 不变；自动轮次运行中（剩 14 轮：259–272）。**第 259 轮（项目 117/130；目标 17/30）**：`str_trim`/`str_rfind` + `&mut str` 读重借（去两端 ASCII 空白子视图；最后匹配字节下标；`&mut str` 可按只读 `&str` 用于 `str_*` 与 `==`/排序混合比较）；checks 358→359、全仓 1330→**1331**；诊断码 99 不变；自动轮次运行中（剩 13 轮：260–272）。**第 260 轮（项目 118/130；目标 18/30）**：`vec_retain`（fn 指针回调稳定筛选；仅 Copy 元素；CS 拒回调）+ `vec_swap_remove`（末尾补位；owned move）；核实更正 `&mut v[i]`/`&mut a[i]`/`&mut p.x`/`&mut s[i]` 已可用；checks 359→361、全仓 1331→**1333**；诊断码 99 不变；自动轮次运行中（剩 12 轮：261–272）。**第 261 轮（项目 119/130；目标 19/30）**：`vec_sort` 原地升序插入排序（整数按符号性/`char` 按码位/`&str` 按内容字节序；稳定；不分配；CS 允许；其它类型 `E-UNSUPPORTED`）；checks 361→362、全仓 1333→**1334**；诊断码 99 不变；自动轮次运行中（剩 11 轮：262–272）。**第 262 轮（项目 120/130；目标 20/30）**：DAP `evaluate` char 字面量/char 局部与解引用/char 比较（转义与 `\u{...}`；控制字符显示与面板一致；char 算术/混比/非法字面量明确报错）；dap 33→34、全仓 1334→**1335**；诊断码 99 不变；自动轮次运行中（剩 10 轮：263–272）。**第 263 轮（项目 121/130；目标 21/30）**：`vec_contains`/`vec_position` 只读线性查找（整数/`bool`/`char`/`&str` 内容；首个匹配；未找到 -1；`&Vec` 活跃可查；CS 允许；其它类型 `E-UNSUPPORTED`）；checks 362→363、全仓 1335→**1336**；诊断码 99 不变；自动轮次运行中（剩 9 轮：264–272）。
L5b-0 x86_64 引导  ✅ **M1–M5 全部完成**：`BLM`、`--boot-image`、默认 freestanding 可启动；
                    QEMU 测试不再用 i386 冒充（见 docs/l5b/boot-m3-handoff.md）
L5b 剩余            ✅ **L5b-4 除零捕获完成**：handler 打印向量/RIP/CS/RFLAGS 后 halt，
                    QEMU 不三重故障（`tests/interrupts.rs` 断言进程 4 秒后仍活着）
                    **桩的 ABI 变了**：异常帧指针作为 handler 第一个参数（64 位 `%rdi` / 32 位 cdecl）
L2.5 语言体验       ✅ **完成**：类型推断边界、`W-UNUSED-VARIABLE`（含**参数**、`_`/`_x` 豁免）、
                    MIR DCE、**浮点字面量**（f64 默认 / f32 后缀 / 四则 / 比较 / int↔float 转换，
                    且 `f as iN` 的 NaN/越界按失败模型 **panic** 而不是 UB）
                    余下只有 LSP hover/inlay hint（属 L6c 编辑体验）
L5c-1 ring3        ✅ 自建 GDT（前 5 项与加载器逐字节一致，所以 CS/SS 不用重载）+ TSS +
                    页表 U 位 + `iretq` 进 CPL3；DPL3 的 `int 0x80` 门；
                    ring3 里 `outb` 被 #GP 拦下（QEMU：帧 CS=0x2B、`cpl=3`）
                    **顺手修了 P0**：`asm!` 出现在块尾时被当右值、输出静默丢失
                    （`Rvalue::Asm` 的 codegen 也不带操作数）
L5c-2a 异常返回     ✅ 错误码向量（#DF/#GP/#PF…）的桩：帧指针 +8、返回前 `addq $8,%rsp`；
                    handler 改写返回帧（CS=0x18/SS=0x20/RSP=内核栈/RIP=继续点）→
                    iretq 回 ring0，**用户态崩了内核继续跑**（串口 `P RIP=…` 后打 `K`）
L5c-2b 页隔离      ✅ **4KiB 页隔离（代码页只读 + 独立页）**：内核那 2MiB 换成 4KiB 页表
                    （恒等、默认 supervisor）；用户代码搬到 `.bss` 里独占的 `UCODE` 页
                    （`P|U` 只读），用户栈页 `P|RW|U`；ring3 读/写/取指都碰不到内核页
                    **P0 修复**：第一版代码页是 `P|RW|U` 且就是内核 `.text` 页 →
                    ring3 改内核代码再骗 ring0 执行（提权）；现已只读 + 独立页
                    杀任务改成**换栈 + jmp**（不再 iretq）；`user_killed` 重启用户任务（五轮：
                    #GP / 读 IDT / 写代码页 / 写 IDT / **取指进内核 .text**）
L5c-3 用户态驱动   ✅ **I/O 权限位图**（TSS.iomap_base + 位图）只授权 `0x3F8..0x3FF`；
                    ring3 的驱动**直接 `outb` 写 UART**（串口 `UT`），再写未授权的 COM2 → #GP →
                    内核杀掉并重启它（`UT P K UT P K`）
                    **坑**：TSS `limit` 必须 ≥ `iomap_base + 128`，否则 CPU 判"位图越界 → 全拒"
                    （limit 等于位图最后一字节的 offset 就已经全拒了）
L5c                ✅ **全部完成**：ring3 + 错误码异常返回 + 4KiB 页隔离（代码页只读/独立页）
                    + 用户态 UART 驱动 + 崩溃重启
L6a 结构化诊断      ✅ `--check` + `--diag-format json`（0 基行列 / UTF-16 列，对齐 LSP）
L6b 包管理          ✅ `lanc pkg lock|verify`（手写 TOML 子集、确定性 lock、成环检测）
L6c LSP             ✅ `lanc lsp`（stdio JSON-RPC、进程隔离、publishDiagnostics）
L6d 编辑器          ✅ `lanc edit`（raw-mode 全屏 + Msg 状态机 + `--script`/`--keys` 可测）
L6e formatter       ✅ **`lanc fmt`（只动空白）**：按 `{}`/`()`/`[]` 嵌套重缩进 4 空格、
                    去行尾空白、tab→空格、空行压缩、保留 BOM；**token 序列不变**（语义保护）
                    + 幂等；`--check` 只报不改；**词法有错就拒绝**（不动文件）
                    不做折行/合并行（Man 用换行分隔语句，那需要"换行不改语义"的规则，留 L6e-2）
L6 设计             ✅ docs/l6/tooling-design.md（L6a 诊断 → L6b 包管理 → L6c LSP → L6d TUI → L6e fmt）
                    **L6 余项 4/4**：LSP hover ✅（`4ad34cf`）、`lanc doc` ✅（`75e4a32`，定义 `///` 语法）、
                    LSP inlay hint ✅（`04d79ea`）、`lanc dap` ✅（`118ef88`：语句级 DWARF 行表 +
                    Windows x64 断点/单步/寄存器/单帧；**第 162 轮补标量局部变量/参数**：`-g` `DILocalVariable`+`dbg.declare` → `DW_OP_fbreg`，DAP Locals；聚合/暂停/多帧仍明确未做）
§0.6-7 内核 unsafe  ✅ docs/l3/kernel-unsafe-policy.md + `lanc audit unsafe`（缺理由即失败）
L7 设计             ✅ docs/l7/release-design.md（冻结清单 / 性能门 / 目标矩阵）
L7 性能门           ✅ 2026-12-12 第 54 轮：中位 **1.001**、≥1.00 **12–14/22**、
                    **唯一 <0.95 是 shifts 0.766，已按 OQ-17-01 批准 waiver**
                    （`Waivers = @{ shifts = 0.75 }` + 发布说明 §2.1）→ 历史执行记录 **exit 0**；
                    但**按 D73/GAP-13 这不构成 1.0 性能门通过**（微基准/waiver/改基准不算证据；需真实负载 + D70 复采）；
                    证据 `docs/l7/bench-2026-12-12-r51.md`；复查 `docs/l7/waiver-shifts.md`；
                    **达标门自第 51 轮起含「边缘项复测」**（首次 <0.95 重编译重测一次）
L7d 交叉 smoke      🟡 aarch64/riscv32/riscv64 QEMU A/S/R；thumbv8m/wasm32 编译级；
                    UEFI COFF+PE32+ **OVMF 启动**（0xE9 0x55）；
                    **Linux 已实跑**（musl build+clippy 绿；QEMU+Alpine 里
                    `--version`/doctor(LSP/--check)/`new`/`--check`/`--emit-ir`/`fmt`
                    以及 **`lanc build` + 运行（退出码 0）** 全过；
                    `docs/l7/linux-host-smoke-2026-12-12.md`）；D61 安装 31 断言 + 第 162 轮 `package.sh` 28 断言（含 tar.zst→install→uninstall 全链路）；
                    **Linux 全量测试/构建仍未验**
L7e 冻结            🟡 **D70 已实现（第 127 轮）**；1.0 门红（安装 PARTIAL、CI 矩阵 2026-12-16 第 195 轮已全绿（run 49785271602 / 1809dab：Windows Tests 1255 项全过 + Ubuntu 绿）；第 196 轮 Rust 固定 1.100.1、release 完整 LLVM 23.1.7 + 严格 Sanity 成功（run 49790009685）、Linux 全量测试；D66 H0–H3 已落地；
                    **性能数据已有（含 waiver），但按 D73/GAP-13 未关闭**（微基准/waiver 不算证据，需真实负载 + D70 复采）；编译/体积 22 对 rustc 实测 0.75×/0.901×；
                    LICENSE=MITNC-1.0 已加、签名 D48 不做）
lanc --emit-asm     ✅ 出汇编（性能调查用；exe 无符号表，之前定位不到 main）
lanc --loop-vec-width ✅ **默认简单循环 4**（`0` 显式关）；call_heavy 0.594→0.814、matvec 0.866→0.986
                    **`auto`** ✅ 按 target 原生位宽÷元素宽度推 VF（x86_64/aarch64=128 位，其余不猜）
                    第 50 轮实测：中位 1.01、13 项 ≥1.00、**2 项 <0.95**
shifts 观察         ✅ 差距量化：只交换 `xor` 操作数顺序就少一条 `mov`（82.9→77.7ms，0.788→0.84）；
                    属后端 RA 启发式，**不改代码生成**（21 章 §15 有复现步骤）
LLVM 参数属性      ✅ &mut→noalias、&T→nonnull+dereferenceable、标量→noundef（§17.2；基准数字无变化）
`--overflow-checks` ✅ on/off 显式覆盖；**D70 已实现：默认所有 -O 级别检查（P0-26，第 127 轮）**；
                    旧 F-4 的默认跟随 -O 已撤销；实测证明 bytescan 的 1.74× 差距**不是**检查造成（开/关同速）
bytescan 根因       ✅ **第 50 轮更正**：不是代价模型问题，是**出口宽度**——C 的 `int main`
                    给 LLVM 截断根，才能把 i64 累加器折成 i32 再向量化；clang 对
                    `long long main` 同样不向量化（54.3ms vs Man 57.5ms）。
                    bench 两项改回 i32 后 bytescan 0.565→1.087、call_heavy 0.814→1.000
                    （`docs/l7/bench-2026-12-12-r50.md`）
L7 边界             ✅ 补 mans.toml；按规划 §0.9 四产品边界自查 6 项全过
词法 BOM            ✅ 带 UTF-8 BOM 的源文件可编（Windows 编辑器默认加 BOM），769 测试
§18 发布/安装       🟡 **命令层 7/7 完成**（`c0460e5`+`69abe16`+`d8de21c`）：`--version`（三行）/
                    `env --json`（10 字段）/ `doctor`（D1–D15：10 项真做 + 4 项如实 skip，负例退 1）/
                    `new` / `build` / `run` / `--help` / `target list|add|remove [--file]`
                    **便携包已能打**：`dist/package.ps1` → zip + SHA256SUMS + manifest.json，
                    解压即用（`--version`/`doctor`/`new`/`build`/`run` 全过；**slim，依赖系统 LLVM；D53 full 包未做**）；doctor **D16** 按
                    manifest 的 sha256 自校验（改一个字节就 `[FAIL] E-DOCTOR-MANIFEST`）
                    **安装器骨架**：`dist/windows/inno.iss`（per-user/只写 HKCU/装完跑 doctor；
                    **ISCC 未编译**——本机没装 Inno）、`dist/linux/install.sh`（`sh -n` + 安装
                    卸载往返真跑过；缺 manifest 拒装、不改 shell profile）`1b641cc`
                    **deb ✅**：`dist\linux\make-deb.py`（Python 写 ar+tar，显式 0755/0644、
                    无 ar 符号表、可复现）→ `man-lang_0.1.0_amd64.deb`；
                    QEMU/Alpine 里 `dpkg-deb -I/-c`、`dpkg -i`、`lanc --version`、`dpkg -r` 全过
                    （`docs/l7/deb-packaging-2026-12-12.md`）；**产物已发 dev-latest**
                    （`scripts\publish-artifacts.ps1` 跑通，D52）
                    **仍未做**：**rpm**（无 rpmbuild，结论见上文档 §7）、**签名**；CI 矩阵文本已写
                    （`.github/workflows/ci.yml`，Windows/Linux x64）**2026-12-16 第 194 轮已实跑**：Actions 一直在跑但 482 次全在 checkout 失败（SHA-256+v4→v6.0.3）；**第 195 轮已全绿**（run 49785271602：Windows 1255 项全过 + Ubuntu 绿）；**第 196 轮 Rust 1.100.1 + release 完整 LLVM 23.1.7 严格 Sanity 成功**；
                    `dist/package.sh` 第 162 轮 Linux 实测 28/28（`docs/l7/linux-package-sh-smoke-2026-12-15.md`）；
                    **§18.8 已逐条可执行化**（`docs/l7/acceptance-18.8.md`）：
                    本机 #10/#13/#15 PASS、#2/#12/#14 PARTIAL，其余 SKIP/⬜；
                    便携包 752,898 B、SHA256SUMS 一致、解压 doctor 0 errors（D16 校验 5 个文件）；
                    SPDX SBOM + **LICENSE=MITNC-1.0** 已进包；**签名按 D48 1.0 不做**（别把 sha256 当签名）

## 轨道（规划 §0.1）

```text
L 核心语言    L0–L7    ← 当前在这里（L5b、L5c 完成；L5 整段收口）
L 长期演进    L8–L9.5   集合/字符串、dyn/闭包、系统/编辑器原语（声明式 UI L10 可选）
L 自举        L11（可选实验，默认不做）
U 桌面 UI / H 硬件 / W Windows / A 本地 AI / E 编辑器   系统侧轨道
```

**AI 铺路 / 加速器基础设施（2026-12-15 用户决定）**：**当前不做、不纳入语言设计/1.0/三环**；原 AI 铺路方向与调研设计已移除。未来若需要，**单独立项、独立仓库，在完整 Man 上改**。

**A 轨道（本地 AI）不阻塞语言核心**，也不在语言里加任何 AI 专用机制：
AI 是用户态服务 + AI 卷 + 推理后端 + 驱动，语言只提供能力（显式分配、
`#[no_alloc]`、`repr(C)`、切片、原子）。
**本地 AI 小模型/事件代理（2026-12-15 补充）**：Pure 08 章规划 **A0–A4**——只在新图片/文档进入**用户授权路径**时按条件做小模型分类/打标/整理建议；**默认关、事件驱动、空闲卸载、资源有上限、无网络、不进 TCB**；**A1a 默认小任务模型（CPU）；A1b 4B/8B 可选增强（默认关、按 S/M/L 硬件档，峰值不低）；A1c 模型槽（用户导入/选择/校验/回滚）**；A 轨道可选、非 Gate-S/P1–P5 底线；**不改语言核心、不加 AI 关键字**；**开源=可审计≠绝对安全**；依赖 GL-08 host std/FFI/GL-04a/b/c + 1.x FS 变化通知（24 §9.4）；语言 17 §3.2.20；三环清单 §3.3。

**N 轨道（原生应用策略，2026-12-15 用户批准；D84；D86 修订；2026-12-19 ED-56）**：Pure **09 章** / **N0–N4**——原生应用=**直接在 Pure 上运行、不依赖 VM**，使用 Pure ABI/Host API/man-ui/能力沙箱；**官方应用语言 = Man-App（应用版，ED-56）；第三方仍可 C ABI/WASM/RZ/VM（不强制第三方全用 Man）；Man System 是系统语言，不用于应用开发**；VM/Windows 兼容是可选旁路；**第一方保底 + 开放 SDK + 契约可替换 + 失败可回退**；P4 后产品/1.x 生态，**不阻塞 P1–P5**；**VM 未安装/已移除时 N 门必须能通过**；不做 WebView/Electron 主模型、不让原生依赖 Windows/VM、不把应用框架/注册表/COM 塞核心（D83）；不承诺原生浏览器/Office/AAA 游戏。语言 17 §3.7.1；三环清单 §3.4；Pure AGENTS；19 D84/D86。

**MR 轨道（多语言运行时区，2026-12-15 用户批准；D85）**：Pure **10 章** / **MR0–MR4**——**Man 语言核心不内置其他语言语法/语义/关键字/运行时**；只补通用 C ABI/FFI/托管原语；Pure 以可选用户态 **运行时区（RZ）+ Host API + Provider 契约**承载 Python/Node/JVM/.NET/Lua/WASM；profile = hosted/embedded/WASM/VM-backed；**VM 提供者显式标注**；运行时区不进 TCB、无全局 PATH/注册表/COM、可删除；P4 后/1.x 可选，不阻塞 P1–P5；不做万能语言 ABI、不承诺全语言/现有 Windows-Linux 应用/反作弊/DRM；原生应用不依赖 RZ/VM。语言 17 §3.7.1、24 §9.5；三环清单 §3.5；Pure AGENTS；19 D85。

**CC 轨道（第三方兼容与移植，2026-12-15 用户批准；D86）**：Pure **11 章** / **CC0–CC3**——第三方支持 Pure 分等级 **Pure VM / Pure WASM / Pure Runtime / Pure Native**；**不强制 Man**；不复制注册表/COM/PATH；PCK=Host API/C ABI 绑定、manifest/包/能力、移植映射表、UI/门户、RZ/VM 接入、测试/标签、示例；VM 不冒充原生；允许闭源；无商店抽成/账号/遥测；不承诺全量应用/游戏/反作弊/DRM/外设；CC 属 P4 后/1.x 可选，不阻塞 P1–P5；兼容层/移植库/VM/RZ 全用户态、不进 TCB。语言 17 §3.7.1；三环清单 §3.6；Pure AGENTS；19 D86。

**UX 轨道（用户/会话/权限/Windows-like 桌面，2026-12-15 用户批准；D87）**：Pure **12 章** / **UX0–UX3**——**完全本地、无云账号/云同步/在线身份/遥测**；安装时创建 **Owner（最高权限；唯一）**；Administrator/Standard/Guest/Custom/Service；**创建用户可指定具体权限**；本地登录/锁屏/切换/注销；UAC-like 提权；本地审计/恢复（无云找回）；**UX0/UX1 纳入 P4 日常可用基线；UX2/UX3 为 P4 后/1.x 可选**；桌面默认 **Windows-like**、高度可定制（主题/布局/小组件/安全模式/回退；沙箱、不进 TCB）；**不是 Win32/注册表/COM 兼容**；**VM 未安装时 UX0/UX1 必须可运行**；不进内核/TCB；不阻塞 Gate-L/Gate-S。语言 17 §3.7.1；三环清单 §3.7；Pure AGENTS；19 D87。

## 阶段纪律（不许跳）

```text
L0 文档 → L1 lexer/parser → L2 typed HIR/MIR → L3 借用/能力
→ L4 LLVM/freestanding（含失败语义）→ L5 驱动 SDK → L6 工具 → L7 1.0
```

- **L0 未冻结，不写编译器代码。**
- **垂直切片未通过（`#[entry]`/`asm!`/`panic_handler`/QEMU 输出 `M`），不写内核/驱动/UI。**
- **L4 是拐点**：不链接 libc、不依赖 CRT、能产裸机镜像。到不了 L4 不谈 OS。

## 硬规则（规划 §4.3 / §0.3，违反即 P0）

1. **`match Ty` 必须穷尽；codegen 禁用 `_ =>`。**
2. **任何"语义层接受、代码生成拒绝"都是 P0。**
3. **每个 `Ty` 变体必须有矩阵测试**（用 `Ty::ALL` 驱动）。
4. **类型随值走**：每个值/place 带 `TyId`；codegen 禁止 `infer_*` / `unwrap_or(I64)`。
5. **单一布局源**：`layout_of(TyId)` 唯一实现；编译期与 LLVM 交叉验证。
6. **静默错值是 P0**：宁可变慢、变啰嗦，也不许错值。
7. **`?` 只用于"上游已报错"**，否则显式诊断。
8. **加 `Type`/`Ty`/`Place`/`ExprKind` 变体后，人工搜所有 `match` 点**——
   `_` 兜底和 `Option` 不会警告（Man 里漏过 3 次）。
9. **一次只动一层**：类型层 → 语义层 → 代码生成，每层单独编译验证。
10. **改源码只用编辑工具**，不用 shell 做行级手术。

## 判断标准

每个构造都要回答：**它出错时是「报错」还是「错值」还是「UB」？**

「错值」（静默算错）一律禁止。详见 `docs/l0/01-failure-model.md`。

**语法总表**：`docs/syntax-changes.md`（58 条决定 + 冲突清单）。
**注意**：`@` 字符串插值已按规划 §7.7 恢复，带 `Format` 类型约束——
`print "x=@x"` 合法，但 `let s = "x=@x"` 报错，要写 `format("x=@x")`。

## ⚠️ 自举（L11）是可选实验

**默认不做。** Rust stage0 是官方编译器；L11 不是 1.0/编辑器/系统的完成标准。

- 尝试前必须先问用户；不要自动开始写 Man 版编译器。
- 先汇报「已到自举门口」，等用户决定。
- 不做 L11 不影响语言/编辑器/系统交付。
- 如果做：stage2 == stage3；Rust 版保留 oracle；不达标不阻塞主线。
- L8–L10（集合/字符串、dyn/闭包、声明式 UI）照常推进，与 L11 解绑。

## ✅ P0 队列（旧 15 条已修；**P0-26 已实现（第 127 轮）**）

来源：`Man语言开发\设计文档\19` 章 §4.1–4.4、`20` 章 §5.2、`README` §4.3。
1.0 门要求"无 P0"（`17` 章 §3.6），所以这条队列**优先于 L6 余项/L7 性能**。
每条修完必须带回归测试；修完把 19 章那行改 ✅、21 章补实测。

| 序 | 编号 | 现象（我的复核方式） |
|---:|---|---|
| 1 | P0-23 | ✅ **已修（批 ①，`10a45c5`）** **有符号减法溢出公式错**：`5-6` 在 `-O0` **误 panic**（QEMU 串口 `BLP`，对照 `6-5` 是 `BLT`）。`lower.rs` Sub 第二项写成 `l`，应为 `l^r` |
| 2 | P0-20 | ✅ **已修（批 ①）** **`as` 零检查**：`struct Point as i64` → `--check` **exit 0**（语义层过、codegen 会拒）→ D29 白名单 + `E-CAST-INVALID` |
| 3 | P0-19 | ✅ **已修（批 ①）** **浮点→整数选错指令**：目标 i32 仍发 `fptoui`（IR 实测）。负值 `(-1.5) as i32` = poison/UB；且我 14:00 加的区间检查**只查范围不查符号**，等于把洞藏得更深 → D30 |
| 4 | P0-13 | ✅ **已修（批 ②，`29a0713`）** **浮点取负发射整数 sub**：IR 是 `sub double 0, %t0`，`llvm-as` **拒绝**（"integer/byte constant must have integer/byte type"）→ 改 `fneg` |
| 5 | P0-21 | ✅ **已修（批 ②）** **`Cap<T>` 可复制**：`E-CAP-COPY` 只在 `diag.rs` 定义与 ALL 表里，**全仓 0 发射点** |
| 6 | P0-25 | ✅ **已修（批 ②）** **user 域 `unsafe` 绕过域限制**：`#[domain(user)] + unsafe { *p }` → `--check` exit 0（D39：应禁止） |
| 7 | P0-15 | ✅ **已修（批 ③-1，`73c3f80`）**：`asm!` 现在必须在 `unsafe` 上下文（`unsafe {}`/`unsafe fn`/`#[naked]`/`#[interrupt]`），否则 `E-UNSAFE-REQUIRED`；全仓测试源已迁移 |
| 8 | P0-22 | ✅ **已修（批 ③-3）**：`MansLibraries` 真索引 + `use` 认函数与常量 + `resolve_with_libs(..., lib_spans)`；QEMU 端到端 `BLK`。遗留：全限定调用 `uart::put(...)` 语法未进 parser |
| 9 | P0-24 | ✅ **已修（批 ③-2）**：验证器改为 CFG 数据流（`live_in = ∪ live_out[pred]` 不动点 + 不可达块用全局活跃打底；重复 live 改块内判定）。回归断言"同一张 CFG 换块编号结论不变" |
| 10 | P0-11 | ✅ **已修（批 ④-2）**：词法出 `AmpAmp`/`PipePipe` 单 token + MIR `lower_short_circuit()` 按 CFG 短路（实测 `false && boom()` 不求值右侧） |
| 11 | P0-14 | ✅ **已修（批 ④-2）**：常量下标 check 期报 `E-INDEX-OOB`；非恒定下标 lower 期插 `index < len` 检查 → trap（QEMU 实测 `BLP`） |
| 12 | P0-12 | ✅ **已修（批 ④-1）**：三种形式都报 `E-UNSUPPORTED` + 替代写法 |
| 13 | P0-17 | ✅ **已修（批 ④-1）**：新增 `E-PARSE-SEMI`，遇分号报错 |
| 14 | P0-16 | ✅ **已修（批 ④-1）**：struct/enum 上 `repr(C)` 放行（与默认布局一致）；其他形式仍报错 |
| — | P1-02 | ✅ **已修（2026-12-12）**：自引用 struct 走两遍类型声明（先占名、后填字段、重算布局）；按值递归报 `E-UNSUPPORTED` |
| — | **P0-26** | ✅ **已修（第 127 轮）**：D70——F-4 撤销，默认所有 `-O` 级别检查整数溢出；`--overflow-checks=off` 仅显式逃逸；`unchecked {}` 仍是性能承诺（`nsw/nuw`）。IR 契约 + QEMU 实测回归 |

> 与之配套的**决策**（已定案，实现时照做）：D23 属性参数三形式、D24 显式 repr(C)、
> D29 `as` 白名单、D30 `fptosi`+区间、D34 真库索引、D38 `;` 报错、D39 user 域禁 unsafe、
> D40 RSP/RBP 在 HIR asm 检查、D35 `None` 必带诊断、D36 `const` 最小集。

## 已知不足（2026-12-11 核对）

- ✅ **属性契约 P0（`df19dae` 已修）**：`repr`/`packed`/`align`/`no_alloc`/`link_section` 等
  未实现属性现在报 `E-ATTR-UNSUPPORTED`，不再静默接受。
  `#[no_mangle]` **2026-12-12 已实现**（符号名不加 `l.`）；`extern "C" fn` **有函数体的定义**
  和**只声明**都已不 mangle，可链接宿主 C 符号（实测 `exit`）；`extern "C" { ... }` 块也已支持；
  **其它 ABI 显式 `E-UNSUPPORTED`**（不再静默当 C）。
  `#[used]`/`#[interrupt]`/`#[unsafe(reason)]`/`size_of` 已实现；**`#[no_alloc]` 2026-12-12 已实现**
  （MIR 调用图不动点检查：直接/间接 alloc/free 都拒绝）。

- ✅ **P0 数组字面量初始化（2026-12-11 已修）**：`[v; N]` 重复字面量漏了整体搬运分支，
  掉进 `store ptr` 兜底把指针写进数组槽 → 通过引用读拿到垃圾值。
  修法：`Rvalue::Repeat` 与 `Aggregate` 一样整体搬运，且**用整体 load/store 而不是
  `llvm.memcpy`**（memcpy 在 freestanding 下是未定义符号）。回归测试
  `repeat_array_literal_is_copied_not_pointer_stored`。

- ✅ **`&&` / `||` 已接通（批 ④-2）**：词法出 `AmpAmp`/`PipePipe` 单 token，MIR 走
  `lower_short_circuit()` 按 CFG 降级（`r = lhs; if r/!r → r = rhs; merge:`），
  **右侧只在需要时求值**。回归 `logical_and|or_short_circuits`（QEMU 串口验证）。
- **局部类型推断 / MIR DCE / 未使用变量诊断**（规划 §3.8 / §8.2b）：
  - ✅ 整数默认 `i32`、注解/后缀优先、**超出 `i32` 无注解即报 `E-LIT-RANGE`**（不再静默截断）、
    初始值无类型报 `E-INFER-AMBIGUOUS`（不再误报"没有初始值"）。
  - ✅ `W-UNUSED-VARIABLE`：未读（含只写不读）的 `let` 绑定；`_` 抑制；**警告单独一条通道**
    （`ResolveResult.warnings`），不塞进 `diags`、不影响退出码；有错时不打，
    JSON 模式下一次编译仍只产出一个对象。
  - ✅ MIR DCE（`l-mir/src/dce.rs`）：不可达块 + 纯计算死赋值；**保守**——调用/`asm!`/
    经指针的读/带投影的写一律保留。跑在借用检查**之后**（别让删死代码改变借用诊断）。
  - ✅ 浮点字面量（L2.5）：`3.14` 默认 `f64`、`1.5f32` 是 f32（超 f32 范围报 `E-LIT-RANGE`）；
    四则 `fadd/fsub/fmul/fdiv/frem`、比较 `fcmp o*`、`as` 双向转换。
    **`f as iN` 在 NaN/越界时 panic**（`fptosi` 对这些是 UB，所以降级时先查区间）。
    **浮点除零不检查**（IEEE：inf/NaN，不是 panic）——整数除零才是失败语义。
  - ✅ LSP hover / inlay hint 已完成（`4ad34cf` / `04d79ea`）；只剩灰色显示（编辑体验，非编译语义）。
  - LLVM 自带的 DCE **不等于** Man MIR DCE。
- **`lanc dap` v1 的边界（`118ef88`；第 162 轮补标量局部变量/参数）**：Windows x64；行断点/继续/单步/寄存器/单帧 + **标量局部变量/参数**（`-g` 发 `DILocalVariable`+`dbg.declare`，DAP 读 `DW_OP_fbreg`；聚合/指针/字符串不发；`docs/l6/dap-locals-2026-12-15.md`）。
  **没做**：聚合/指针/字符串/枚举/切片变量、`evaluate`、词法块结束隐藏、运行中 `pause`、多帧/CFI 回溯、跨平台 DAP（Linux/裸机）；`next` 只识别常见 `E8`/`FF /2` call，间接调用可能退化成 `stepIn`；`stopOnEntry` 时 RSP 可能未调整。
  非 Windows 直接报错。
- **`unchecked { }` 的边界**：块内整数 `+ - *` 假设不溢出（`nsw/nuw`，溢出=UB），
  块外仍守**D70 默认全检查**；`/ %` 的除零检查不变。它是**上下文关键字**，`let unchecked = 1` 仍合法。
  **要 wrap 用 `Wrapping<T>`/`wrapping_*`，不要用 `unchecked`。**
- **复合赋值**：`+=`/`-=`/`*=`/`/=`/`%=` 已实现（D45），
  place 只求值一次（`a[next()] += 1` 的 `next()` 只调一次）；语句级，不支持链式。
- **`static` / `const` 初值（2026-12-19 GL-11a 首刀）**：`static`/`static mut` 初值现支持数组字面量、`[v; N]`（非零也可，`[0; N]` 走 `zeroinitializer`）、结构体构造 `S(..)`、嵌套数组/结构体、`const` 引用；`const` 可在表达式里读取（标量：整数/浮点/`bool`/`char`；单层聚合：元素/字段为标量的数组/结构体）。**仍不支持**：初值里的算术/位运算/负号/类型转换/函数调用/枚举/字符串/引用其它 `static`；`const` 作数组长度；**嵌套聚合的 `const` 读取**（静态初值可嵌套）；`const` 泛型/位域/编译期断言/`const fn`。`static`/`static mut` 初值现在也在 `check()` 里按声明类型检查。`docs/l5b/interrupts-design.md` §4.1 的 `IdtEntry` 结构体形式现在**可写**（数组/结构体字面量初值）；`static mut` 访问仍需 `unsafe`。
- **`static mut` 的名字在表达式里是"它的地址"**（类型 `*mut T`），不是它的值：
  要读写得解引用（`*COUNTER = *COUNTER + 1`），直接 `COUNTER = 1` 会报
  `E-NOT-A-PLACE` + `E-TYPE-MISMATCH`（L5c-2b 踩过）。取地址写 `IDT as usize`。
- **改 `scripts\*.ps1` 要保留 UTF-8 BOM**：`edit` 保存会丢 BOM，PowerShell 5.1 按 ANSI 读会解析失败；
  改完用 `[IO.File]::WriteAllText(..., UTF8Encoding($true))` 补回。
- **属性参数**：支持裸标识符 / 整数 / **位置字符串** / `key = "字符串"`；
  `#[link_section(".data")]`、`#[unsafe(reason = "...")]` 都能写。
  `#[jni]` 等属性仍未实现。
- **字面量不能直接做 asm 操作数**：`in(reg) 0u8` 会报 E-UNSUPPORTED。
  要先 `let` 到局部变量再传。**这是显式报错，不是静默丢弃**。
- **`str` 没有布局**：`let s = "abc"` 报 E-UNSUPPORTED（等 L8 的 String）。
- **L8 切片 v1（2026-12-12，951 测试）**：`&[T]`/`&mut [T]` 参数、`&[T;N]` 实参强转、
  `xs.len`、`xs[i]` 读写、运行期边界 trap **都已运行级验证**。
  关键事实：`&[T]` 是 **16 字节胖指针**（不是 8 字节引用）；LLVM `{ i8*, i64 }` 按聚合传参；
  **不能**给 `&[T]` 加 `nonnull`；`field_offset` 必须给两字段偏移。
  **v1 不做**：子切片 `xs[a..b]`、`str`/`&Vec<T>` 直接遍历（切片/数组/Vec 值已支持 D63）、
  切片模式；下标只接受 `usize`（不做整数提升）；
  切片长度运行期才知道 → 无常量越界编译期诊断。
- **`Format` 只能出现在 `format` / `print` / `format_into` / `kprint` 调用里**（其他位置用会报
  `E-FORMAT-MISUSE`）；阶段 B（`format_into`）与 C（`kprint`）已实现，只剩阶段 E（trait 统一）。
- **trait impl 静态分派已实现（D65，第 112 轮）**：`impl Trait for Ty` + `recv.m(args)` 可用；
  **固有 `impl Ty` 已支持（第 114 轮，固有方法优先）**；**关联函数 `Ty::new(...)` 已支持（第 115 轮，仅结构体）**；**未做**：trait 签名里的 `Self`、泛型 impl、枚举关联函数、`dyn`/vtable（D67）；
  **字段/方法自动解引用**（第 113 轮）：`p.x`（`&T`/`&mut T`）、`self.r`、`self.m()` 直接可用。
  **`dyn Trait` 已端到端可用（D67，第 116–118 轮）**：`&dyn Trait`/`&mut dyn Trait` 胖指针 +
  `&x as &dyn Trait` + vtable 动态分派；对象安全 `E-DYN-NOT-OBJECT-SAFE`；设计 `docs/l9/dyn-design.md`。
  **未做**：`dyn Fn`/捕获闭包（D64 S3）、trait 签名 `Self`、泛型方法。
  **`dyn Fn(A) -> R` 语法已落地（D67 S3a，第 119 轮）**：语义（闭包值/thunk vtable）显式 `E-UNSUPPORTED`；
  设计 `docs/l9/dyn-fn-design.md`（S3b 闭包值+直接调用、S3c `&closure as &dyn Fn`）。
  **捕获闭包已可用（D67 S3b-1，第 121 轮）**：按值快照、嵌套穿透、直接调用；`Cap` 捕获报 `E-CAP-COPY`。
  **`&closure as &dyn Fn` 已端到端可用（D67 S3c-1，第 123 轮）**：签名级 vtable + 通用 thunk；
  捕获闭包可传 `&dyn Fn` 参数/存集合；`&fn_ptr as &dyn Fn` 显式拒绝。D67 收口。
  **捕获闭包已按 D64 推迟**（没有命名闭包类型的语法/无 `dyn Fn`，捕获闭包只能局部用；
  设计草案 `docs/l9/capture-closures-design.md`），等 trait 系统一起做；
  `?`/`Result`/`Option`/`Vec`/`String`/切片/闭包（不捕获）/函数指针**已经实现**（见上方进度）。

## ⚠️ 规划 §0.6 规定的顺序（2026-12-11 更新，**优先于本文其他部分**）

**L5b 代码之前必须先做完契约修补**，顺序不许调：

1. ✅ P0 乘法溢出 —— 已修（`Rvalue::OverflowFlag` + `smul/umul.with.overflow`，769 测试）
2. ✅ `Format` 进 L0 类型系统（`docs/l0/03-type-system.md` §2.2）
3. ✅ `asm! options(...)` —— `pure`/`nomem` 去 sideeffect，`E-ASM-OPTION`
4. ✅ `docs/l5/formatting-design.md` —— 规划 §7.8 拆 A–E（B–E 等 L8）
5. ✅ `@` 插值阶段 A（`60dfcbc`）：Format/Str 类型 + 语法 + 三个诊断码
6. ✅ 状态源同步（2026-12-11：769/`8dbf420`）
7. ✅ **内核 `unsafe` 策略**：`docs/l3/kernel-unsafe-policy.md` + `lanc audit unsafe`（缺理由即失败）
8. ✅ **属性契约 P0**（`df19dae`）：18 个未实现属性（`repr`/`packed`/`align`/
   `no_alloc`/`link_section`/`no_mangle`/`inline`/`cfg`/`derive`/…）改为报
   `E-ATTR-UNSUPPORTED`；同时把「断言 repr(C) 被接受」的旧测试改成锁新契约。
9. ✅ **x86_64 引导（L5b 前置，必须先做）** —— 工具链/引导，不是语言特性；`docs/l5b/boot-x86_64-design.md`
   **约束（仍然成立）**：QEMU multiboot 只收 ELFCLASS32（默认 ELF64 产物「退出码 1、零输出」；
   加 multiboot2 头也一样），所以 64 位内核必须由 32 位代码接手、自己切长模式。
   **选定路径 A**（32 位加载器 + 内嵌 64 位 blob），五里程碑 M1–M5 **全部完成**：
   M1 `B` ✅ → M2 `BL` ✅ → **M3 `BLM` ✅** → **M4 `--boot-image` ✅** → **M5 默认可启动 ✅**
   M3 的坑：`.eh_frame` 是孤儿段，被 lld 排在 `.text` 前 → 入口偏离基址 → 静默卡住。
   已用 `/DISCARD/` + 链接期 `ASSERT(ADDR(.text) == base && _start == base)` 锁死
   （`docs/l5b/boot-m3-handoff.md` §2/§4）。
   M5 的语义：`--freestanding` 在 x86_64 上产可启动镜像；要内核 ELF 用 `--kernel-only`。
10. ✅ **L5b 剩余代码** —— **L5b-2 / L5b-3 / L5b-4 全部完成**
    取 ISR 桩地址只有 asm 符号引用一条路（v1 没有函数指针，`<fn>_isr` 是 codegen 契约，
    写错在汇编期报 undefined symbol）。**普通函数符号带 `l.` 前缀**（`l.user_main`），
    只有 `#[interrupt]` 的桩是 `<name>_isr`（无前缀）——两者别搞混。
    中断桩 ABI：**第一个参数是异常帧指针**（64 位 `%rdi` / 32 位 cdecl 压栈），向量号不传。
    提醒：`static mut` 的访问**要求 `unsafe`**（`E-UNSAFE-REQUIRED`）；
    IDT 要 16 对齐就写 `#[repr(align(16))]`（`static` 上只支持这一种 repr 形式）。
11. ✅ **L2.5 语言体验增量**（完成）：推断边界、未使用诊断（含参数）、MIR DCE、
    **浮点字面量**（§3.8 / §8.2b）；只剩 LSP hover/inlay hint（属 L6c）。
12. ✅ **L5c 用户态全部完成**：L5c-1 进 ring3、L5c-2a 错误码异常可返回、
    L5c-2b 4KiB 页隔离（代码页只读 + 独立页）、**L5c-3 用户态 UART 驱动 + 崩溃重启**
    （`docs/l5c/usermode-design.md` §7/§8，含两个 P0/坑的记录）。
    **仍然不是完整隔离**：同一地址空间（没有独立 CR3/进程镜像）、用户栈页没开 NX（W^X 未做）、
    无 guard page、`RFLAGS.IF=0`（用户态不接硬件中断）、没有进程表/页分配器。
    中断桩 ABI 补充：**带错误码的向量帧指针偏移 +8、返回前必须弹掉错误码**。
    **别用"改帧 + iretq"杀任务**：换栈 + `jmp` 更直接（两者必须同一条 asm）。
    **I/O 位图**：`TSS.limit` 必须 ≥ `iomap_base + 128`，否则全拒。

**L5-format 阶段 B–E 已移到 L8 之后**（规划 §0.6 顺序第 5 条）：
它要 `String`/`Vec`/`Result`/`?`/泛型/trait/方法/切片，**那是 L8 的东西**，
现在硬做会返工。不要再把它当「L5 的一部分」。

规划原话：「不要先写 `@`/asm options，再回头补类型规则；那会重演"实现先于语义"的坑。」

另：规划 §0.5 L5b-2 **要求 `static mut` 全局**（`[0u8; 2048]` 初始化），
这与 `docs/l5b/interrupts-design.md` 里"栈驻留替代"的决定冲突——
**以规划为准**，L5b 要做 `static mut`。

## ⚠️ 规划 §0.7 选定的开发顺序（2026-12-10 07:46 新增）

```text
Gate-L  语言：L0–L7（1.0）→ L8 → L9 → L9.5（Drop/泛型/并发/Cap 撤销/包可见性）
Gate-E  编辑器：U0 → U1 → U2 → E0 → E1 → E2 → E3 → E4 → E5（全 Man）
Gate-S  Pure：S0 → S1 → … → S7；U3/U4 在 S4 后
可选    L10（声明式 UI）、L11（自举，全项目最后一步）
```

**关键**：顺序是「语言（含 L9.5）→ 编辑器（含 U1/U2）→ 系统」，
**不是**「系统 → UI → 编辑器」，也不是并行三线；上一环 Gate 未过不写下一环代码（D72）。

- 语言 1.0 先冻结；编辑器不反向定义 v1 核心。
- 编辑器要 `String`/`Vec`/`Result`/`?` + 回调 → **L8/L9 必须在 E5 前**。
- UI 核心 U1/U2 是**独立可移植库**（先跑 host），不等系统的合成器。
- **D72 严格串行**：Gate-L 未过不写编辑器；Gate-E 未过不写 Pure；E0–E4 不再“早开始”，也不再有 Tauri/Rust B 期。

### 规划状态（2026-12-14 大改后核对）

- **仓库实际：1255 条测试**（第 193 轮 `check.cmd` 求和；以 `status/manifest.json` 为准）
  / 状态源见 `HANDOFF.md` / 功能基线 `f93d747`（默认 VF=4）
  （语句级 DWARF 行表 + `lanc dap` v1 + L7d 交叉 QEMU 启动 + §18.8 可执行化 + SPDX SBOM/CI 文本 + check/DCE + fuzz smoke + edition 校验 + D40 RSP 拒绝 + CLI/关键字契约 + Tier2/UEFI 启动 + no_mangle/自引用 struct/unchecked/复合赋值已通）
  （旧 P0 15/15；**P0-26 D70 已实现（第 127 轮）**；L6 余项 4/4；L7c 根因已定位；L7p 命令层 7/7）。
- 规范来源已切到 `Man语言开发\设计文档\`（见开头「规范来源」节，D28）；
  旧 `新语言设计路径.md` 降为历史基线，不再修改。
- **P0 进度：15/15 全修完；P1-02 自引用 struct 已修（2026-12-12）**；
  19 章那几行已改 ✅ 并附证据，21 章 §7 有每批修复前后对照。
- 旧 `Man语言底层实现.txt` 是 736/`53443b8` 的历史快照，**已过期，不再作为状态源**。
- 以 `AGENTS.md` + 仓库实际状态为准；发现旧数字仍以本节为准。

## 进大阶段前必须做的

**全量检查一遍**（不是只跑 check.cmd）：

```powershell
cargo fmt --all --check
cargo clippy --workspace --all-targets
cargo test --workspace
git status --porcelain
```

外加：契约测试（诊断码 ↔ 文档双向一致）、规划文件是否又被改过
（`Get-Item 新语言设计路径.md | % LastWriteTime`）。

## 收工前必须做的

- 跑 `scripts\check.cmd`，全绿
- 更新 `docs/` 下对应阶段的文档
- **若改过设计文档/规划/清单**：先跑 `scripts\sync-workspace.ps1` 更新 GitHub 工作环境备份
- 提交（工作区干净）
- **运行 `powershell -NoProfile -ExecutionPolicy Bypass -File scripts\github-sync.ps1 -Message "..."` 同步源码到 GitHub；产物用 `powershell -NoProfile -ExecutionPolicy Bypass -File scripts\publish-artifacts.ps1` 发到 dev-latest（见上节；不 bump 版本）**

## 环境

```powershell
$env:PATH = "$env:USERPROFILE\llvm\bin;$env:USERPROFILE\.cargo\bin;$env:USERPROFILE\git\cmd;$env:PATH"
cd 'C:\Users\20823\Desktop\Man语言开发'
```

工具链：Rust 1.100.1、LLVM 23.1.7（`C:\Users\20823\llvm`）、Git（`C:\Users\20823\git`）
