# 候选 C+3 / E4（`9b504a93`）发布准备度摘要（**2026-12-24 版：H3 8h 完成→E02 EXECUTED；IR-24 建议 CLOSED_BY_REVIEW（带限制；待 P15）；29FI 23/6/0/0；计数 4/24/0/4/1/0 不变**；23 版保留）（verify；2026-12-23T19:57:54+08:00；**C+2 保留缺陷候选**；非 release-ready/未发布）

> 派生文件：C+2 readiness（`verify-release-readiness-2026-12-23-c2.*`；33 checks；DEFECT 2）为基线 + C+3 delta；完整 33 checks 明细见 `verify-release-readiness-2026-12-23-c3.json`（本文件摘要）。依据 D114–D117；**E4 `9b504a93`**（E3 `f989ef49` 作废）；**D116 本地重打**归档 `Man大文件\candidate-c3-9b504a93`（10 项；非 GHA；`run_id=local`；未上传 dev-latest）；**C+2 E2 保留缺陷候选**（DEFECT 2 保留于 C+2 readiness）；B5 不入；不写 29/29、F-04 全过、C+2/C+3 release-ready、发布；P0 不 waiver；L2。

## 汇总（33 checks）

- **EVIDENCE_PRESENT 4**：REL-01、REL-02、REL-06、GL11D-07。
- **PARTIAL 24**：GL09-01…11、GL10-S1…S5、GL11D-05/06/08、REL-03、REL-04、**REL-07**（C+3 clean VM/审计/C03/E01/E02；余 E02-H3/Windows/物理/arm64）、**REL-08**（FI-FIND-01：C+3 已修+clean VM；IR-31 OPEN→P11；C+2 保留 DEFECT 2）、**REL-09**（FI-FIND-02：C+3 已修+clean VM；IR-32 OPEN→P11；F-02/F-03 未关）。
- **MISSING 0**；**ENV_BLOCKED 4**（GL11D-01/02/03、REL-05）；**BLOCKED 1**（GL11D-04）；**NOT_RUN 0**；**DEFECT 0**（C+2 的 DEFECT 2 保留在 C+2 readiness）。
- **release_gate_ready=false；Gate-L NOT_PASSED；1.0 未完成；无发布；C+3 非 release-ready**；P0 不 waiver；L2。

## C+3 交付/审计（verify）

- **10 项**：6 包 + `install.sh`（`38645def…`，第 10 项；tar 不含）+ `SHA256SUMS`（6 行）/`SHA256SUMS-linux`（4 行）+ local-build `release-provenance.json`（commit=E4；`run_id=local`；无 run_url；assets=9；items_total=10；sums_ok=true；unlisted=[]；is_signed/is_release=false）。
- **一致集** PASS 14/0；**Strict** `-ExpectCommit 9b504a93` OK/0；**audit-packages** OK/0（3 包 manifest.commit=E4；sums 4 行含 install.sh）；**WSL rpm** 23/0/0；**clean-SDK inventory** PASS（477/464/454/uuid9/28-28；commit=E4）＋ **RunHello**（env 代理）PASS；**clean VM**（E4 tar `dc6e629c…` + 交付 install.sh `38645def…`；离线）**19/19 PASS**（D4 user-keep 闭环）。
- **E4 CI** `51314533415` success（E4 gate）；**E3 作废**；本地 checks 384/0/1（run1 383/1 = IR-28 flake）；checks bin 385/1；workspace base E2 1753/6/1747/1749（不写 1771）；**不冒充 GHA**；IR-34 候选按 D117 覆盖声明。

## 29 FI / F / IR

- **29 FI（2026-12-24 08:4x 更新）：**27/2/0/0**（B01/B02/B03/D01 EXECUTED；B04 保持 PARTIAL+候选（FI-FIND-05/IR-41）；E03 PARTIAL）**（E01/E02 EXECUTED；H3 8h 完成 5639/5639/0；C03 限定 PASS；剩余 B01/B02/B03/B04/D01/E03；历史 17/12 → 22/7 → 23/6）；**不写 29/29**。
- **F-04**：CLOSED_WITH_LIMITATIONS 不变；**F-03/F-02 OPEN**（不因 C+3 自动关闭）。
- **IR**：IR-31 [P0] OPEN、IR-32 [P1] OPEN（P11 闭合意见）；IR-33 [P2] OPEN（readiness 已反映 2 gaps）；IR-34 [P2 候选] E4 身份/计数声明；IR-30 closed；IR-29/24/28 open。

## 待/红线

- **independent P11**（E4 范围/10 项/local-build 声明/两 hash/IR-31/32/IR-34/C+2 保留/残余限制）→ Lead/用户冻结；**Windows clean VM FI 批次 Lead/用户**；**H3 22:00**（verify 不启动）；F-02/F-03；发布由用户决定。
- 不写 C+2/C+3 release-ready、已发布、IR-31/32 已闭合、F-04 全过、29/29；P0 不 waiver；L2。

---

## IR-36 / IR-37 / P11 / P12 更正与更新（2026-12-23 20:2x；verify）

- **IR-36 更正**：本文件此前“C+2 归档未动/未改/归档未被修改”的声明，**在 18:23:25–20:07:36 区间不实**——C+2 归档/audit 与 F-02 fixtures a01/a02 的 `SHA256SUMS` 被 **repair-487 干跑经 NTFS 硬链**改为 592B/6 行（verify 18:20:40 干跑用 temp 副本，非写入源；verify 未写 C+2 归档/fixtures）。Lead 20:07 已还原为 **514B/5 行 `88ff6f05…`** 并打断硬链；C+2 其余 9 文件、C+1、C 未变；**C+3 不受影响（本文件 C+3 结论/哈希/clean VM 不变）**。
- **verify 复核（20:1x）**：C+2 `ARCHIVE-SHA256` **9/9 bad=0**；C+2 `SHA256SUMS` 5/5、`SHA256SUMS-linux` 3/3；provenance `sums_ok=true`；Strict `-ExpectCommit be292d70` **OK/0**；`fsutil hardlink list` 各仅自身；`C:\tmp\c3sim2`/`c3sim-archive` 已删；fixtures a01/a02 `SHA256SUMS`=514B/88ff；**副本复跑 A01/A02 检测成立**。详见 `verify-ir36-c2-archive-recheck-2026-12-23.{md,json}`、`verify-ir36-a01a02-rerun-2026-12-23.txt`、`verify-ir36-c2-strict-2026-12-23.json`、`verify-ir36-a01-strict-2026-12-23.json`、`verify-ir36-a02-strict-2026-12-23.json`。
- **更正范围**：凡本文件（或 verify 其他 C+2 期文档）称“C+2 归档未动/未改”者，均以 `verify-ir36-c2-archive-recheck-2026-12-23.*` 为准；**C+2 归档/fixtures 后续只读**；临时 sim 必须复制、**不得硬链**真实归档/fixtures；“未动”声明须有 hash/时间校验。
- **P11（`b831db43`）**：C+3/E4 交付/10 项/clean VM 19/19 复核通过；IR-31（P0）、IR-32（P1）、IR-33、IR-34 → **CLOSED_BY_REVIEW**；IR-35（本地重打边界）OPEN；IR-36 已还原+verify 复核（待 P12）；IR-37 已更正；C+3 **未冻结/未 release-ready/未发布**（冻结待 IR-37/P12；发布由用户）；F-02/F-03 OPEN；F-04 不变；P0 不 waiver；L2。
- **IR-37**：本批已更正 clean-vm JSON `candidate/trigger`→E4 `9b504a93`（原 E3 值保留于 `metadata_correction_IR37`）；readiness c3/c2 `c3_progress`→E4/local（E3 作废、历史保留）；runbook 标 E3/`candidate-c3-f989ef49` 作废并改为 E4/`candidate-c3-9b504a93`；readiness c3 计数按 Lead 口径 **4/24/0/4/1/0 不变**（REL-08/09 PARTIAL；C+2 readiness 保留 DEFECT 2 + IR-36 注）。
- **P12**：待 independent 复核 IR-36/IR-37/IR-35/C+2 保留/C+3 不变；C+3 冻结待 IR-37/P12。

- **readiness 计数（Lead 口径）**：C+3 保持 **EVIDENCE 4 / PARTIAL 24 / ENV 4 / BLOCKED 1 / DEFECT 0（33 checks；4/24/0/4/1/0）**；REL-08/09 仍 PARTIAL（P11 CLOSED_BY_REVIEW 已记录；不因此改写计数/不写全过）；C+2 readiness 保留 DEFECT 2 + IR-36 注。

---

## Windows clean Win11 C+3/FI 归并 + D119 冻结候选 + P12（2026-12-23 20:3x；verify）

- **Windows clean Win11（Lead `61876013`；`winfi-c3-windows-2026-12-23.*`；verify 复核 `verify-winfi-c3-review-2026-12-23.*`）**：`Man-F04-Win11-BIOS`（Win11 LTSC 26100；user `man` 非管理员；同一 VM 清理 baseline **非全新快照**；在线未抓包）。**C+3 full PASS**（E4/LLVM 23.1.7；doctor 0/0；new/check/build/hello 0）；**portable PASS**（slim 预期 doctor 1/3）；**Inno C+2→C+3→C+2→C+3 升级/回滚 exit0**（C2/C3/C2/C3；doctor 0/0）；**B05/B08（文件占位 exit4 无半装；非真磁盘满/ACL）/B09（缺失→重装修复）/D03（安全卸载+损坏 manifest 未告警观察）/D04 PASS（限定）**；B01/B02/B03/E03 **PARTIAL**；**D01/B04 未跑**；B10 未复跑。**verify 只读复核 raw（未重跑 Win11）**；raw 与 Lead 声明一致。
- **29FI 归并**：B05/B08/B09/D03/D04 → **EXECUTED_VERIFY**；**29 例 = 27 EXECUTED_VERIFY / 2 PARTIAL / 0 / 0**（2026-12-24 08:4x；B01/B02/B03/D01 归并；余 **B04（FI-FIND-05/IR-41 候选；真实路径待测）**、E03（PARTIAL）；历史 23/6→27/2）；**不写 29/29**；P0 不 waiver。
- **readiness**：C+3 计数 **4/24/0/4/1/0 不变**（REL-07 PARTIAL：Windows 批次已并入；余 E02-H3、B01/B02/B03/B04/D01/E03、IR-35、物理/arm64/真实断电、Windows 注入）；C+2 readiness **DEFECT 2 保留 + IR-36 注**。
- **P12 `7cb9debe`**：IR-36/IR-37 **CLOSED_BY_REVIEW**；IR-35 **OPEN**；P11 FI 闭合仍成立；C+3 未受 IR-36 影响。
- **D119（`61876013`；`candidate-c3-freeze-2026-12-23.md`）**：**C+3 冻结为候选**（E4 `9b504a93`；归档 `candidate-c3-9b504a93`；D116 本地重打/`run_id=local`/未上 dev-latest/无签名）；**非 release-ready/未发布；发布由用户；当前不建议发布**；冻结携带 IR-35 边界/D116 声明/IR-36 事件/残余限制。
- **IR-35 仍 OPEN**：非 GHA/本地重打、同机构建；Linux musl 交叉+C+2 LLVM；C+3 Rocky/RHEL/Fedora 未复测；clean-SDK env 代理；full zip 反斜杠；非全新快照/在线未抓包；版本夹具/D01/B04/E03 注入未做；B10 未复跑。F-04/F-03/F-02 不因此关闭。
- **P13 按需**：IR-35 边界/Windows WinFi 复核/C+3 冻结；verify 证据 `verify-winfi-c3-review-2026-12-23.*`、`verify-29fi-execution-plan`（22/7/0/0）。
- **D121 用户发布冻结（2026-12-23）**：整个 Man 语言设计彻底完成前**不发布**（不发正式/pre-release/候选包；**不上传 C+3 到 dev-latest/GitHub Releases**；不对外宣告可用）；**C+3 仅内部冻结候选**（D119）；dev-latest 仅内部开发产物（是否停更待确认）；**不因发布冻结停止收口**；发布解除需完成+用户同意；P0 不 waiver；L2。
- **D124（最终口径；承 D121–D123）**：**只停 GitHub Release**（不建/不更新 dev-latest/pre-release/正式/Release Assets）；**其他 GitHub 正常上传**（源码/提交/CI/Actions artifacts）；内部测试包仅本地；C+3 仅内部冻结候选；已有 dev-latest=R27 历史不新增、不删/不私有化（未要求）；停 release.yml Release publish（Lead 不改 CI/无 token；停用前勿 push main）；正式发布待全清单+全测试+用户同意；收口继续；P0 不 waiver；L2。
- **IR-38 Linux 复现（`verify-ir38-linux-d03-repro-2026-12-23.*`）**：Linux/C+3 clean VM：损坏已装 `install-manifest.json` 后 `--version`/`doctor` 均 rc0 不告警（跨平台确认）；plain `--uninstall`/C+2 `--force`/E4 `--force` 重装均 **fail-closed rc1**（提示手工删除路径；无静默删除/半删）；Windows Inno 卸载安全。**IR-38 仍 OPEN**（P2；非 P0/P1；建议 doctor 告警/诊断码+可行动恢复；不阻断冻结/FI 闭合）。
- **D125/D126（发布冻结最终）**：设计清单写入——**彻底弄完（1.0 全清单+全部门+全测试/验收+用户同意）前不上传 Release 包**；**release.yml 已停（主线 `56b9f52b`：push 触发移除/仅 workflow_dispatch 构建自检、上传 `if:false`、contents:read）**；其他 GitHub 正常；内部包仅本地；用户删已上传 Releases；dev-latest=R27 历史不新增；正式发布再恢复；C+3 内部冻结候选；P0 不 waiver；L2。

---

## H3 8h 复核 + E02/IR-24（2026-12-24 06:0x；verify task-22；`verify-h3-overnight-c2-2026-12-24.*`）

- **H3 8h（2026-12-24 06:02:11 完成；C+2 `be292d70` worktree）**：全量 JSON SHA **`8d71f211…`**（19,905,568B；本地归档不入库）；日志 SHA **`30aa0fcb…`**；SHA256SUMS 5/5 匹配；5639/5639/0；28803.08s；iter exit 全 0；5 指标预算内；**200-deep-nesting exit=1 为 stress_h3 显式允许的 0|1（非失败；禁止 101/超时）**；H3 SOAK PASSED/H3_EXIT=0；22:00 执行策略/22:01 pwsh 失败→22:02:06 重启成功；主线 B6 并发 29 提交 → **非静默基准/非性能结论**；**H3 不关 IR-29**。
- **E02**：cargo 1747/0/6 + H1 120 + H2 30 + fuzz smoke 2000/1000/500 + H3 8h → **verify 建议 EXECUTED_VERIFY**（限制：C+2 E2 基线/非静默并发/单次 8h/IR-28 仍 OPEN/H3 不关 IR-29；P0 不 waiver）。
- **IR-24**：H3/E02 缺失项已满足 → **verify 建议 CLOSED_BY_REVIEW（带残余限制）**；若 P15 认为属"限制"可改 CLOSED_WITH_LIMITATIONS；**待 independent P15/Lead 定**；verify 不单方关闭。
- **29FI**：**23 EXECUTED_VERIFY / 6 PARTIAL / 0 / 0**（剩余 B01/B02/B03/B04/D01/E03；**非 29/29**）；**readiness 计数 4/24/0/4/1/0 不变**（REL-07 仍 PARTIAL：B01/B02/B03/B04/D01/E03、IR-35/38、物理/arm64 等；REL-09 PARTIAL：C+2 保留 DEFECT 2 + IR-36 注）；P14/IR-39：dev-latest（R27）仍存在、用户删/复核（未删前不写已删）；D124–D126 发布冻结；C+3 内部冻结/不发布；需 **independent P15** 复核；P0 不 waiver；L2。

---

## task-24 并行执行（2026-12-24 07:3x–07:5x）：C03 C+3 抓包 / E03-Linux / Windows round2 窗口就绪

- **C03 C+3**（`verify-c03-c3-capture-2026-12-24.*`）：pcap 142 包；pre-arm 119（OS boot/settle：snapd/changelogs/DNS/NTP/HTTPS Canonical）；静默 23 包仅 **IPv6 NTP/DNS**（ntp.ubuntu.com）；**IPv4=0；IPv4 egress-deny+LOG 生效（0 尝试）**；**IPv6 未阻断**→不写绝对零外连；无 lanc/安装器外连；**C03 仍 EXECUTED_VERIFY（限定）**。
- **E03-Linux**（`verify-e03-linux-entry-llvm-2026-12-24.*`）：入口损坏 rc127；缺 clang/ld.lld/LLVM→doctor/构建可行动错误；恢复/卸载零残留；**E03 仍 PARTIAL**（Windows DLL/CRT/入口待窗口）。
- **Windows round2 窗口就绪**：夹具 `Man大文件\winfi-round2-2026-12-24\`（0.1.1 verify-only `9856abc1…`；C3/C2/C2-CORRUPT/full/portable；SHA256SUMS/README）；`scripts/verify-winfi-round2.ps1`+`run-winfi-round2.cmd`+`verify-winfi-round2-runbook-2026-12-24.md`；**待 Lead/用户 Win11 窗口（约 3–6 分钟 + B01 手工双击/UAC）**；0.1.1 同 E4 payload 仅版本号、不进 C+3/不发布。
- **F-02/F-03**（`verify-f02-f03-remaining-2026-12-24.md`）：仍 OPEN，不擅自关；29FI **23/6/0/0**（不写 29/29）；C+3 内部冻结/不发布；P0 不 waiver；L2。
- **C03 C+3 v2（全协议；`verify-c03-c3-capture-v2-2026-12-24.*`）**：IPv4+IPv6 LOG+DROP（LOG 在 DROP 前；正控 EGRESS4+EGRESS6 各 1）；armed 窗口 OS DNS/NTP 尝试 235 次被拦并归因；无 443/80/产品尝试；post-arm 无单播 egress；**v1 LOG 顺序错已更正（EGRESS 0 作废；pcap 保留）**；仍不写绝对零外连；C03 仍 EXECUTED_VERIFY（限定）；非 P0。

---

## Windows round2 v2 归并（2026-12-24 08:4x；`verify-winfi-round2-v2-review-2026-12-24.*`）

- **B01 → EXECUTED_VERIFY（限定）**：手工非管理员（env.admin=false）/当前用户/**未弹 UAC**（用户观察）；E4/LLVM 23.1.7/doctor 0/0/manifest 0.1.0/menu3/reg/path1；hello/--run rc0（用户观察）；限：手工/单次/截图与 hello 记录在用户/Lead 处。
- **B02/B03 → EXECUTED_VERIFY**：0.1.0→0.1.1→0.1.0 manifest；B03_uninstall exit0/1s/全清；限：同 E4 payload（verify-only）/elevated token。
- **D01 → EXECUTED_VERIFY**：损坏 C2 exit1 安全、缺失无操作、合法 C2→C2 be292d70、C3→E4；卸载 exit0 全清。
- **B04 → 未通过/缺陷候选（不轻放）**：中断（unins=True）→重装 rc0 完整→**卸载 exit=1/90s/residual 全在**；D01_clean 再卸 exit=1；D01 fresh 卸载 exit0 全清 → 非脚本/环境，B04 中断→重装路径真实问题候选（高置信 partial uninstaller 未修复；待 `scripts/verify-winfi-b04-repro.ps1` unins 日志/哈希）；Lead/independent 定级（新 FI-FIND/IR 候选）；B04 仍 PARTIAL；P0 不 waiver。
- **E03 → PARTIAL**（覆盖补齐：baseline rc0；入口/DLL N/A/clang/lld-link/LLVM/libvcruntime；ld.lld Windows N/A；ucrt.lib 未触发）。
- **29FI = 27 EXECUTED_VERIFY / 2 PARTIAL（B04、E03）/ 0 / 0**；**不写 29/29**；readiness 计数 4/24/0/4/1/0 不变；F-02/F-03 仍 OPEN；C+3 冻结/不发布；L2。

---

## B04 归因更正（P19c `9cb4c11f` / D150；2026-12-24 09:0x）

- 更正：B04 中断遗留**陈旧 unins000**；重装已**新建 unins001/注册表→unins001**；v2 脚本与旧 repro 硬编码 `unins000`→跑的是陈旧路径；`D01_clean` 非 fresh；**真实用户路径（注册表 unins001/开始菜单）未测**；不写"重装未修复/产品卸载失败"。
- 真实异常=中断遗留部分 uninstaller+重装未清理陈旧 unins000（双卸载器/恢复清理不完整）。**FI-FIND-05 候选 P2（真实路径失败或残留 unins*→P1；P0 不成立）；IR-41 [P2] 候选 OPEN**；**B04 保持 PARTIAL+候选、不关闭**；29FI 27/2 不变；readiness 4/24 不变；F-02/F-03 OPEN。
- repro v2 `scripts/verify-winfi-b04-repro.ps1`（枚举 unins*/注册表/开始菜单；陈旧对照；PS parse OK；待 Lead/用户跑）→ P19d 定级；旧 repro（硬编码）作陈旧路径对照。

- **B04 repro v2 挂起 → v3**（2026-12-24 09:1x–09:2x）：v2 在 PSDirect 08:45 启动后 >13min 无结果（高置信 `Start-Process` 开始菜单 `.lnk` 启动交互卸载器 + end-only 无进度）；已改 **v3**（不执行 `.lnk`/UI；读快捷方式 target 以 `/VERYSILENT` 跑；硬超时+Kill；增量 `progress.log`/`.partial.json`；自动清残留；预算 280s）；**待 Lead/用户重启 VM 后跑→P19d**；B04 保持 PARTIAL+候选（FI-FIND-05 P2/IR-41 P2）；29FI 27/2、readiness 4/24 不变；F-02/F-03 OPEN。

- **B04 v2 partial 回收 + v3.1（2026-12-24 09:3x）**：**实际卡点=hash 锁**（`[B] reinstall C3` 后 `Get-UninsFiles` 对锁定 `unins001.dat` `Get-FileHash` → null → terminating error；非 `.lnk`）；**partial 证据**：A 注册表 `unins001` 卸载 **exit0 但残留 `unins000.exe/.dat` + prefix**（**满足 P19c 的 P1 条件（P1 证据候选）**）；fresh clean；A stale exit1；B 未执行；**v3.1** 已修（安全 `Get-FileSha` 重试/FileShare.ReadWrite/不抛；重装重试；增量 progress/partial；硬超时；不执行 `.lnk`）待跑→**P19d 定级**；B04 保持 PARTIAL+候选；29FI 27/2、readiness 4/24 不变；F-03/F-02 OPEN。

- **B04 v3.1 挂起复盘 + v4（2026-12-24 12:2x）**：v3.1 于 09:05:41 `uninstall[fresh] done` 后停（partial phase=fresh_install；停点=Run-RegistryUninstall return→Save-State→Scenario A 之间；无 stderr；根因未定案）；**v4 分段短版**（`scripts/verify-winfi-b04-repro.ps1`：Mode A/B；无 fresh 对照；无 log_tail/大状态；每步+Save 前后日志；安全 hash；硬超时；预算 120s/mode；待重启 VM/guest 控制台跑约 60–90s each）→ **P19d**；B04 保持 PARTIAL+候选（A registry 已见 unins000* 残留→P1 条件证据）；29FI 27/2、readiness 4/24 不变；F-03/F-02 OPEN。

- **B04 v4 结果（2026-12-24 12:16–12:17）**：A 33s/B 25s、无挂起；**A 注册表 unins001 exit0；B Start Menu target=unins001 exit0（interactive_click=false）**；reg/menu/PATH 清；**残留陈旧 unins000.exe(4,452,610B)+unins000.dat(0B)+prefix**（Inno `Failed to delete directory (145)`×3）；fresh clean；stale unins000 exit1；→ **P1 条件确证（A/B）**；**FI-FIND-05 P1；IR-41 P1 OPEN（不关闭）**；P0 不成立；**B04 保持 PARTIAL+候选**；repair task-36；P19e 待 verify+independent；29FI 27/2、readiness 4/24 不变；F-03/F-02 OPEN；不写 29/29；不写"产品卸载失败/重装未修复"。

- **v22（P19d/P20 采纳）**：**v22（P19d/P20 采纳，independent c43e4b7b）**：41 发现 / CLOSED 24 / OPEN 8（P0 3：IR-01/02/03；**P1 1：IR-41**；P2 4：IR-28/29/35/38）；**FI-FIND-05 P1；IR-41 P1 OPEN**；B04 保持 PARTIAL+候选；P0 不成立；repair task-36；P19e；29FI 27/2、readiness 4/24 不变；F-03/F-02 OPEN；C+3 冻结/不发布；不写 29/29；P0 不 waiver；L2。

- **IR-42 [P0] OPEN（R-12/R20 回归；2026-12-24 13:0x；`verify-r12-ir42-r20-2026-12-24.*`）**：P20 `a78dbcee` 独立复现 FP（旧 a3 误报）+ unsound FN（新 b3 接受）；R20 回归高置信；**R20 CI/回填暂缓（无 backfill；不计 clean 收口；若回填须标 IR-42）**；R21 WIP（check.rs +45 未提交；12:26:41 快照 11/11 符合正确语义——**临时观察非验收**）；待 R21 提交+回归测试+门/CI+independent；GAP-03/GL-11c OPEN；P0 不 waiver；**C+3 不受影响**（不含 R16–R20；sums 未变）；v24 42/OPEN 9（P0 4）；29FI 27/2；F-03/F-02 OPEN。

- **R21 IR-42 hotfix + B04 repair-496（2026-12-24 13:4x；`verify-r21-ir42-2026-12-24.*`、`verify-b04-repair-496-p20b-2026-12-24.*`）**：R21 `4c6c80c2`（门 805.9s/1795/borrow 63；新测试 `same_fn_vec_borrow_then_field_vec_move`；R20 测试保留）；**verify R21 构建 12:29:00 11/11 符合正确语义（正式验收证据；FP K/B Allow；FN P2/P4/P7/P11 Reject；对照正确）**；R21 CI/回填待；R20 CI run `51507322840` success 但 **HOLD/不 backfill/不 clean**；**归因冲突（P20 R20 回归 vs R21 非 R20/R5+R1）未定案 → independent P21**；IR-42 仍 OPEN；GAP-03/GL-11c OPEN；C+3 不受影响。B04：repair `89e7dfbe`/`4c014919`（`[InstallDelete]`+`[UninstallDelete]`；31 ALL PASS；full TEMP `feb2fe1d…` A/B/fresh 零残留）；证据已审；**P20b 干净 VM 待跑**（`scripts/verify-winfi-b04-p20b.ps1`；Fresh/A/B/L；single unins000/target=unins000/exit0/零残留；双卸载器或残留=FAIL）；B04 保持 PARTIAL；IR-41/FI-FIND-05 P1 不关闭；v24 42/OPEN 9（P0 4）；29FI 27/2；F-03/F-02 OPEN；P0 不 waiver。

- **P21 定论 / IR-42 当前（2026-12-24 13:2x；`verify-r21-ir42-2026-12-24.*` §5）**：**非 R20 回归**——P21 `60cdf009` 独立代码链：R5 `c318feaa`（非入口块 vec_push 映射）+ R1 `4eec1911`（静态 holder_base）既有；R18 依赖；R18/R19/R20 均受影响；R20 非引入者；**P20“R20 回归”撤回**；R21 修复验证 **verify 11/11 + P21 24/24**；**IR-42 仍 OPEN**（待 R21 CI run `51512273795` 完成/backfill——verify API 13:02 `in_progress`；docs R-12 更正 task-42；R18/R19 复现确认或代码链接受；P21b）；R20 CI success 但 **HOLD/不 backfill/不 clean**；GAP-03/GL-11c OPEN；C+3 不受影响；v25 42/CLOSED 24/OPEN 9（P0 4）；29FI 27/2；F-03/F-02 OPEN；P0 不 waiver。

- **R21 CI/回填 + P20b 结果（2026-12-24 13:2x；`verify-r21-ir42-2026-12-24.*` §6、`verify-b04-repair-496-p20b-2026-12-24.*` §4）**：**R21 CI run 51512273795 completed/success**（verify API 13:07；updated 13:02:14；4 job 全绿）+ **回填 `dd410ec0`**；归因/docs 更正 `d83dba06`（非 R20；manifest `ir42.title` 已改）；R20 无 backfill/HOLD；**IR-42 仍 OPEN**（剩 R18/R19 复现确认或代码链接受 + P21b/Lead；关闭由 independent/Lead；GAP-03/GL-11c OPEN）。**B04 P20b clean-VM PASS 4/4**（Fresh/A/B/L；单个 `unins000`、reg/菜单 target=`unins000.exe`、卸载 exit0、prefix/unins/menu/reg/path 全清；fresh clean；L 旧 C3 中断→新装→单一 000；无 145 残留/双卸载器）；归档 `b04-p20b/vm-2026-12-24-run3/`；**B04 保持 PARTIAL+候选；IR-41/FI-FIND-05 P1 OPEN 不提前关闭**；待 independent P20b/Lead/C+4；C+3 不动；29FI 27/2、readiness 4/24、v25 42/OPEN 9（P0 4）不变；F-03/F-02 OPEN；P0 不 waiver；L2。

---

## 11. P21b 闭环同步（2026-12-24 13:4x；`0693c4c3` / D165 `674952be`；verify 侧记录同步，不代签）

- **IR-42 → CLOSED_BY_REVIEW（P0）**：P21b 核验全部关闭条件——R21 修复（门 805.9s/1795；verify 11/11；P21 24/24）；**R18/R19/R20 各 5/11（2 FP+4 FN）、R21 11/11**（R22 `a62031e6` 矩阵 + P21b 独立复跑），非 R20 归因实证闭环（R5 `c318feaa`+R1 `4eec1911` 既有；R18 依赖；R20 非引入者；P20 撤回）；R21 CI `51512273795` success + 回填 `dd410ec0`；docs `d83dba06` 更正；R20 HOLD/不 backfill/不 clean。**GAP-03/GL-11c 仍 OPEN；P0 不 waiver**。
- **IR-41 → CLOSED_BY_REVIEW（P1）；FI-FIND-05 关闭**：P20b clean VM Fresh/A/B/L PASS 4/4（verify 8aeed473；P21b 复核）；repair `89e7dfbe`/`4c014919` + full-fix docs `297df6c0`。
- **B04**：修复后构建（`feb2fe1d…`）→ **EXECUTED_VERIFY（限定：clean VM P20b 4/4 + Legacy L；非 C+3/E4；TEMP full）**；**C+3/E4 旧构建 B04 仍 PARTIAL**（旧 C3；C+3 冻结未重打；不回溯）；**C+4 待用户拍板**（内部候选，不发布）；B04 非 29/29。
- **29FI 28/1/0/0**（P21b/Lead 采纳；B04 fixed-build PASS 非 C+3；E03 PARTIAL；C+3/E4 旧构建 B04 PARTIAL 另记；非 29/29）；**readiness c3 4/24/0/4/1/0 不变**（C+3 候选未变；C+4 重算）；F-03/F-02 OPEN；F-04 CWL。
- **v26**：42 发现 / CLOSED_BY_REVIEW 26 / CWL 1 / FIXED 4 / PARTIAL 4 / OPEN 7（P0 3：IR-01/02/03；**P1 0**；P2 4：IR-28/29/35/38）；42 校验通过。
- **R22**：`a62031e6`（IR-42 归因闭证矩阵 + R20 `*r0` 边界测试；borrow 64；测试 1796；门 910.1s/1796/0/6/146+QEMU 8/8；无核心代码改动）；**R22 CI run 51517506048 待回填**（verify API 13:27 in_progress；回填后核仅 ci/release 未触发）；R20 HOLD；R23 待续；**P21c 待 R22 CI/C+4**。
- **状态/边界**：verify 只同步记录，不代签关闭；C+3 冻结/不重打；无发布；P0 不 waiver；L2；task-24 保持 in_progress 至 R22 CI 回填核验/P21c。

---

## 12. C+4 验证结果（2026-12-24 14:4x；task-48；用户 13:5x 暂停）

- **Windows clean VM P20b + 图标：PASS 4/4**（C+4 installer `9fd24720…`/91,416,132B；Fresh/A/B/L；`failed_checks=[]`；single `unins000`；target=`unins000.exe`；卸载 exit0；零残留；L 旧 C3 中断→C+4 新装→单一 000；`-CheckIcons`：man.ico canonical `7b72b228…`/manifest/Docs+Uninstall `IconLocation={app}\man.ico,0`/HKCU DisplayIcon/setup+unins bitmap `e5f0438c…` 全通过；`lanc.exe` PE 图标 known limitation、不判失败）。
- **Archive audit：PASS 24/24**（`candidate-c4-7539ff37`；pinned `7539ff37`；10 items；SHA/SBOM；无 R23；C+3 `98d3fd81…`/C+2 `88ff6f05…` 未动；无 Release/dev-latest；release.yml 停用；图标；Linux tar/deb/rpm/install.sh 静态）。
- **R22 CI/回填**：run `51517506048` success + 回填 `fee5bfc9`（post-pin docs-only；4 job 全绿；仅 ci；release 未触发）；archive pin 时 pending 标记保留、不重打；R20 HOLD；R23 不入 C+4。
- **Linux clean VM：PENDING**（phase1 staged：`C4VM_PHASE1_STAGE_DONE`/`NET_UP`/`EXTRACT_OK`；phase2 离线运行因 runner 时序未跑；暂停后不启动新 VM；按用户暂停记录 pending；rpm 原生/离线 NOTE/ENV）。
- **C+4 29FI 28/1/0/0**（B04 fixed-build C+4 PASS；E03 PARTIAL；非 29/29；C+3 旧 B04 PARTIAL 保留）；**readiness c3 4/24 保持**；C+4 独立 readiness 4/24/0/4/1/0；C+4 **非 release-ready**；待 independent P21c/Lead；不代签；不发布；P0 不 waiver；L2；**暂停，恢复需用户明确指令**。

---

## 13. D176 更新（2026-12-24 18:1x）：C+4 Linux clean VM PASS 43/0/1；IR-43 [P0] → **C+4 不可验收/final DEFERRED**

- **Linux clean VM**：**43 PASS / 0 FAIL / 1 NOTE**（QEMU TCG；Ubuntu 24.04.5；phase1 在线 staging → phase2 `-nic none` 离线；tar/deb/install.sh 安装/卸载/零残留/SBOM/包校验/sums；raw `Man大文件\c4-linux-results\`；`verify-c4-linux-2026-12-24.*`；rpm NOTE/ENV；E03 build NOTE/ENV）。
- **IR-43 [P0] OPEN**（条件多候选 `vec_push` FN；R22 代码；C+4 含）→ **C+4 不可验收 / 非 release-ready / 不可关闭；final DEFERRED；不重打；P0 不 waiver**；R23 授权修复轮（不进 C+4）；**verify 独立复现**：C1–C3 rc=0（UNSOUND_FN）、L1 rc=1 E-BORROW-CONFLICT、A/B 对照符合、rustc 1.100.1 C1–C3 E0506/L1 E0499+E0506（`verify-ir43-repro-2026-12-24.*`；C+4 pinned portable lanc `377eba05…`；未用 target/debug R23 WIP）。
- C+4 evidence：Windows P20b+图标 4/4、audit 24/24、Linux 43/0/1、R22 CI success+回填 `fee5bfc9`（post-pin；仅 ci；release 未触发；不重打）；**C+4 29FI 28/1（事实证据；B04 fixed C+4；E03 PARTIAL；非 29/29；C+3 旧 B04 PARTIAL 保留）**；readiness c3 4/24 保持；C+4 独立 4/24（证据口径；not release-ready）；**v29 44/CLOSED 27/OPEN 8（P0 4：IR-01/02/03/43；P1 0；P2 4；IR-44 CLOSED_BY_REVIEW）**。
- 不代签/不写 C+4 已验收/已通过/已关闭/已发布；C+3 冻结/C+2 只读；R20 HOLD；R23 WIP 未触碰；待 independent/Lead C+4 final + R23 修复 + 用户 C+5 决定；L2。
