# 待修专项第 472 轮（修复 AI 新窗口 463–502 第 10 轮）：临时目录卫生巡检与清扫 + 脚本化；F-03 口径按 D107 校正（2026-12-22）

> 修复 AI 新窗口（463–502）第 10 轮；项目 **472**；goal 轮次头 11/40（本轮在主线 B4-R6 门中只读开展：只清 `%TEMP%` 陈旧测试残留与写自有文档，不跑 cargo/不碰共享文件/门后再提交）。
> 来源：待修 **临时目录卫生巡检**（强杀/退出残留清理；`lanc lsp`/`lanc dap`/`lanc doctor`/编译/`lanc test`/boot-image 等；已有多轮清扫，仍开放）+ 待修 **F-03**（按 Lead 新决策 **D107** 校正候选资产集口径）。

## 1. 临时目录卫生（扫描/清扫/脚本）

### 1.1 现状（清扫前，2026-12-22 19:47）

- `%TEMP%` 顶层的测试/工具残留匹配项（`lanc-*`/`man-*`/`manlock-*`/`manbomb-*`/`man_lsp-*`/`d61-*`）：**865 项**，其中 **>24h 陈旧 799 项（832.3MB）**、最近 24h 66 项。
- 大头：`man-full-sysroot-verify` 425.6MB（10 天前）、`man-full-static-verify` 282.6MB（10 天前）、`man-compile-bench` 36.4MB、`man-fast-export-*.dump` 31.5MB、`man-rel-check` 22.1MB、`man-i32` 7.1MB、`man-dbg-test` 6.4MB、`d61-share` 2.8MB。
- 原因：集成测试/手工探针直接在 `%TEMP%` 用**固定名**目录（`lanc-array-elem-flags`、`lanc-boot`、`lanc-real-bench`、`man-*` 等）；`lanc` 自带 `sweep_stale_temp_dirs` 只覆盖 **`<pid>` 后缀**模式（`lanc-<pid>`/`lanc-dap-<pid>`/`man-test-<pid>`/`man_lsp-<pid>`/`lanc-boot-image-<pid>`/`lanc-doctor-smoke-<pid>`），固定名测试目录不会被自动清扫 → 逐日累积；另有强杀/中断遗留（`lanc-*` 门产物）。

### 1.2 新增可重复脚本：`scripts/temp-hygiene.ps1`（ASCII-only，PS 5.1 兼容）

- 只处理 `%TEMP%` **顶层**匹配 `-Patterns` 的项；默认排除 `man-upgrade-backup-*`/`man-stage-backup-*`（升级备份，宁可保留）。
- **安全守卫**：`cargo`/`lanc`/`rustc`/`qemu-system`/`iscc` 运行时默认拒绝（exit 2），除非 `-Force`；`-Force` 仍只动 **≥ `-MinAgeHours`** 的项（旧项不可能属于刚启动的测试）。
- 年龄阈值 `-MinAgeHours`（默认 24）；`-DirsOnly`；`-IncludeLogs`（默认保留 `*.log/*.txt/*.json/*.md`，可能是在用证据）；`-WhatIf` 只列不删；`-Json` 写机器可读摘要；跳过 reparse point；删不掉（占用）计入 `skipped` 并报告。
- 实现修正：`remaining_matching` 改用 `Test-Path` 复核（`FileSystemInfo.Exists` 是枚举快照，首版会误报已删项仍存在；已修）。

### 1.3 执行（三轮；主线 B4-R6 门运行中，均 `-Force` + 年龄阈值；只删陈旧项）

| 轮 | 参数 | 删除 | 释放 | 说明 |
|---|---|---|---|---|
| 1 | `-MinAgeHours 24`（含目录+文件，保留日志） | **597 项** | **829.7MB** | 10 天前的 `man-full-*verify` 等；0 skipped |
| 2 | `-MinAgeHours 1 -DirsOnly` | **41 项** | 2.5MB | 上一轮门（17:26–17:38）留下的 `lanc-*` 测试目录；当前门（19:46 起）目录 <1h 保留 |
| 3 | `-MinAgeHours 24 -IncludeLogs` | **202 项** | 2.6MB | >24h 旧日志/文本（如 `man-r*-p51.log`、`man-clean-AGENTS.md` 等旧导出） |
| 合计 | — | **840 项** | **≈834.8MB** | 0 skipped；C 盘可用 1229.7→1230.5GB |

- **清扫后**：匹配项 **32 项**（22 目录 + 10 文件，全部为当日/在跑门产生；最旧 `man-b4r1-precheck.log` 12:47、`lanc-help.txt` 12:55）；当前门产生的 `lanc-*` 目录（如 `lanc-checks`、`lanc-<pid>`、`man-b4r6-gate.log`）**保留**。
- 证据 JSON：`docs/l6/repair-472-temp-hygiene-2026-12-22.json`（第 2 轮 `-MinAgeHours 1 -DirsOnly` 摘要：targets=41、deleted=41、freed=2.5MB、remaining=224；第 1/3 轮统计见上表与控制台输出）。
- 守卫实测：测试活跃时不带 `-Force` → `REFUSE: active build/test/emulator process(es): cargo.exe:…, qemu-system-x86_64.exe:…`，exit 2（未删任何项）。
- **边界（如实）**：测试固定名目录跑测后**仍会残留**（未逐个改测试清理；`lanc` 自动清扫只覆盖 `<pid>` 模式）；本次是显式清扫+可重复脚本，跑测后重跑脚本即可；`-IncludeLogs` 会删 >24h 的 `%TEMP%` 日志（默认不删）。

## 2. F-03 口径按 D107 校正（文档更新）

- Lead **D107**（`设计文档/19` §4.30）：**候选 C 必须是一套一致的 CI/dev-latest 发布集**（同 C 的 Windows full/portable/Inno + Linux tar/deb/rpm + `SHA256SUMS` + `release-provenance.json`）；**本地重建 Windows 4 资产 + stage 仅作 pre-audit**，**不得与 CI Linux 集混合成候选**；dev-latest 当前 portable 旧 12-12、provenance 缺 → **当前不合格**；F-03 Linux 本机 Strict 由 Lead 后台经 Windows 代理下载 C 资产（约 1h，放 `Man大文件`）供预审。
- 已更新 `docs/l7/release-candidate-assets-2026-12-22.md`：明确「本地重建 = pre-audit，不是候选」；候选定义按 D107；当前 dev-latest 不合格项（portable 旧、provenance 缺、与本地重建不同）；**C 漂移**（`0c7224aa` 之后 crates（8a7c77e5 等）/dist（`e6456fa6`）/`ci.yml` 有变更 → 新候选 C 需 Lead 冻结后重发一致集）。
- **本轮 Linux 资产下载尝试（如实，已放弃）**：直连约 2.8MB/min/流（20s 0 字节超时）；本机代理 `127.0.0.1:60721` 实测约 66KB/s（12s 801KB/2MB）→ 455MB 需约 2h；Lead 已在后台下载到 `Man大文件\f03-linux-0c7224aa`（19:45 起，19:47 时 0MB）→ 我不重复下载、不删他人进程；本地全量 Strict 等 Lead 下载完成或一致重发集。
- 待修 F-03 行同步为 D107 口径余项；F-05 余项不变（`release.yml` 挂接 portable+provenance 重发一致集）。

## 3. 待修清单同步

- **临时目录卫生**：改为余项（清扫 840 项/≈834.8MB + `scripts/temp-hygiene.ps1` 可重复；剩：测试固定名目录跑测后仍残留，跑测后重跑脚本）。
- **F-03**：改为 D107 口径余项（本地 pre-audit 完成；候选=一致 CI/dev-latest 集，当前不合格 → 需 F-05/CI 重发 + Lead 冻结新 C；Linux 本机 Strict 由 Lead 后台下载预审）。
- F-02 余项/F-04/§18.8/DAP 长期不动。

## 4. 主线 / 锁 / 清理

- 主线 **B4-R6 门**运行中（锁 `mainline B4-R6 gate 19:46:42`；cargo/qemu 活跃）：本轮只做 `%TEMP%` 清扫 + 自有文档；**不跑 cargo、不碰共享文件、门结束再写仓库/提交**（D91）。
- 计数：不改代码/测试 → 测试数不变（以 `manifest` 为准）；口径：**Gate-L 未过、无发布、1.0 未完成**。
- 我的下载 curl 已全部终止（只留 Lead 的下载）；临时草稿在 `C:\tmp`，提交后清。
