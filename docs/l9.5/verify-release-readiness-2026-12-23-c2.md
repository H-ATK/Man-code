# 候选 C+2（release 标识 `be292d70`；源 `dee27428`；base C+1 `6881e9a3`）发布准备度审计（C p18 基线 + C+2 delta；**候选；17:35 开工/P10 定稿后更新：FI-FIND-01 P0/IR-31、FI-FIND-02 P1/IR-32 → DEFECT 2；C+2 发布阻断/C+3 待定；C03 已执行；非 release-ready/未发布；不写 release-ready/F-04 通过**）

> 角色：并行 AI-2 `verify-release`（task-14）。Lead 指示：C+2 = C+1 E + repair 482/483 + E2；release `51250121568`；clean Win11 C+2 由 Lead；verify 做 C+2 9 项/Strict/audit-packages/WSL rpm/clean-SDK/smoke/档案/EV/readiness 并复审 clean Win11 证据；C+1/C 归档不动；B5 不入 C+2；不写 C+2 release-ready/F-04 通过；F-03/F-04 待 P8；F-01 已 closed（元数据）。
> 证据：本文件 + `verify-release-readiness-2026-12-23-c2.json`（`scripts/verify-c2-readiness.ps1`；C p18 基线+C+2 delta） + `verify-candidate-c2-evidence-regen-plan-2026-12-23-p14.json` + `verify-f03-candidate-c2-full-audit-2026-12-23.{md,json}` + `verify-sbom-license-audit-be292d70-2026-12-23.{md,json}` + `verify-candidate-c2-{integrity,ci,release}-2026-12-23.json` + `verify-f04-windows-clean-sdk-{c2-inventory,c2,repair-smoke-c2,fix482,c1-fail}-2026-12-23.json` + `verify-f04-windows-clean-vm-c2-raw-2026-12-23.txt` + Lead `f04-windows-clean-vm-c2-2026-12-23.md`（main `3b0b94e2`）。C p18 原样保留；C+1 readiness（post-review）原样保留。

## 1. 身份/发布/计数

- **C+2**：候选/发布标识 **E2=`be292d70`**；源/打包 **F2b=`dee27428`**；base C+1 E=`6881e9a3`（缺陷候选；保留）；C=`b1d569b8` 固定；C+2 = C+1 + repair 482/483（`dist/package.ps1`、`dist/windows/clean-sdk-link-smoke.ps1`、docs/l7）+ E2（gate/counts/manifest）；无 B5/crates/Cargo/CI；dist/linux 同 C+1；C/C+1 归档不动；B5 不入 C+2。
- **release**：**`51250121568`**（workflow_dispatch；candidate-c2；head E2；**completed/success**；dev-latest updated 04:59:20Z；provenance commit=E2/run/sums_ok/audit findings=0/is_signed=false/is_release=false；jobs linux-full+windows-full（Lead 确认；API rate limit 13:46 后回填明细））。
- **计数（C+2 实测；attempt2）**：门 12:28:45–12:45:04（~979s）PASS：**1749/0/6**（tests 1753/ignored 6/cargo-passed 1747/reruns 2；QEMU boot smoke PASS；未单列 8/8）；**attempt1（12:19:41–12:27:28）失败**：`no_alloc_rejects_indirect_calls`（单测；单独重跑通过；疑似负载 flake；如实记录）；`manifest@E2` commit=F2b/tests=1749/candidate C+2；`counts@E2` commit=F2b/totals 1753/6/1747/1749/2；E2 资产 commit=E2。
- **C+2 CI**：F2 `51244156779` success、F2b `51247221910` success（四 job；linux audit **1636/0/6/144/0**；windows doctor 0/0）；E2 `51249876607` 快照 in_progress（待回填）。

## 2. 33 checks 汇总（C+2；P10 定稿后 +REL-08/REL-09 DEFECT）

- **EVIDENCE_PRESENT 4**：REL-01、REL-02、REL-06、GL11D-07。
- **PARTIAL 22**：GL09-01…11、GL10-S1…S5、GL11D-05、GL11D-06、GL11D-08、REL-03、REL-04、**REL-07**（29 FI 部分执行后：A 7/7 + Linux 子集 + B07 dnf + Lead Windows 证据；E01/E02 P0 待主线/H3；Windows 注入/C03/物理待；2 gaps 交 Lead/P8；无完整 P0 签核/发布检查表）。
- **MISSING 0**；**ENV_BLOCKED 4**：GL11D-01/02/03、REL-05；**BLOCKED 1**：GL11D-04；**DEFECT 2**：**REL-08（FI-FIND-01 P0/IR-31；install.sh payload 校验）**、**REL-09（FI-FIND-02 P1/IR-32；ENOSPC 半装清理/安全卸载）**（P10 定稿；原 31 项状态不变；total 31→33）。
- **release_gate_ready=false；Gate-L NOT_PASSED；1.0 未完成；无发布；P0 不 waiver；C+2 含 install.sh P0/P1 → 不可 release-ready/发布阻断；C+3 待 Lead/用户定；不写 C+2 release-ready/F-04 全过。**
- 关键项：**REL-02** 9 项/Strict/audit/WSL rpm/clean-SDK inventory+env 代理 hello/repair smoke（Inno 安装树 28/28）/**clean Win11 PASS**（Lead）；**REL-01** F-01 CLOSED_BY_REVIEW（元数据一致）；**REL-06** 元数据一致（P7 收口；F-03/F-04 重开非元数据）；**GL11D-07** C+2 CI（F2/F2b 四 job 绿；E2 待回填）；**GL11D-06** PARTIAL（tree-equiv）；**GL10-S4/GL11D-08/REL-04** PARTIAL（F-04 余项）；**REL-03** PARTIAL（CI 覆盖/IR-27 接入残余）。
- **EV p14**：**ok 9 / stale 4 / missing 1 / drift 4**；ok=H3-SOAK-1/2、H2-NIGHTLY（12-22 批；按 base C 日期）、LINUX-AUDIT（C+2 重跑 git_head=E2）、COUNTS（源 F2b）、MANIFEST（源 F2b）、ARTIFACTS、SBOM-LICENSE、VERIFY-AUDIT；stale=CONFORMANCE、REALBENCH×2、ELF（tree-equiv）；missing=H3-OVERNIGHT；tree_equiv 6；drift 4。

## 3. 审计/clean-SDK/clean Win11（详见 full audit）

- 9 项 hash=provenance=sums；**Strict OK/findings 0**；**audit-packages OK/findings 0**；**WSL rpm 23 PASS/0 FAIL**（`rpm -qpl` 30 路径含两 SBOM；`%{LICENSE}`=MITNC；payload E2+LLVM；doctor 0/0；SBOM 两路径/14 文件哈希；`--root` 零残留）；Windows full **477/464/um 454/uuid 9**；**clean-SDK inventory `-RequireAll28` PASS**（28/28；required 0 missing）；env 代理 `-RunHello` PASS；**repair smoke C+2 full+Inno 56 PASS/0**（Inno 安装树 28/28；clean-SDK hello；卸载零残留）；**C+1 F2P FAIL**（uuid；um 426；28/28 missing）；fix-482 预验证 PASS。
- **clean Win11（Lead；C+2 正式资产；离线）**：full/Inno `--version`=E2+LLVM 23.1.7、doctor 0/0、build/hello run exit0、Inno 安装/卸载 exit0 零残留；portable slim 预期；verify 解析 raw RESULT 复核一致。

## 4. F/IR 状态（P8/Lead 定；verify 不自行关闭）

- **IR-26**：支持关闭建议（根因修复 + 28/28 full/Inno + clean Win11 full/Inno hello PASS + F2P；限制：Inno 内部未直接读、clean Win11 为 VM）。
- **IR-27**：根因/CI 未捕获确认；C+2 含 clean-sdk smoke（`-RequireAll28`）+ guard；**CI workflow 未改**（C+2 无 CI 改动）→ CI 接入为残余建议。
- **F-01**：CLOSED_BY_REVIEW（元数据；不重开）；**IR-22**：FIXED_AWAITING_REVIEW。
- **F-03/F-04**：**OPEN**；C+2 clean Win11 Windows 基础项 PASS；**余项**：Windows 升级/回滚/持久 clean VM/Inno 内部、C+2 clean Linux VM、RHEL/Rocky、arm64、物理/真机、物理 air-gap；EV tree-equiv/H3-overnight/29 FI；F-02 余项/H3/P0 OPEN；**由 independent P8 + Lead 定**；不写 C+2 release-ready/F-04 通过。
- **C+1**：缺陷候选（归档保留；非 release-ready）；C 归档不动；B5 不入；post-C 实验仅引用。

## 6. P8/Lead 收口更新（`dcc6f47f` / `8a3d4a39`；verify `33c65cbb` 已验收）

- **P8**：IR-26/IR-27/IR-25 → **CLOSED_BY_REVIEW**；新增 **IR-28 [P2] OPEN**（gate attempt1 `no_alloc_rejects_indirect_calls` flake；单跑过；根因未定位；CI/门观察）；**IR-08 FIXED_AWAITING_REVIEW（F-03 仍 OPEN）**；IR-06 OPEN（F-04 余项）；F-01 保持 CLOSED_BY_REVIEW；**F-04/F-03/F-02/H3/29 FI/P0 OPEN**；F-04 不建议此时关闭。
- **Lead `8a3d4a39`**：**冻结 C+2 E2=`be292d70`**（源 F2b=`dee27428`；base C+1 E=`6881e9a3`；载体 `candidate-c2-be292d70`；C/C+1 保留）；**C+2 非 release-ready/未发布**；**F-04 严格口径，不书面豁免**；IR-27 CI 接入 clean-sdk smoke 为后续建议（C+2 后不改 CI）；C+2 clean Linux VM 未跑→F-04 余项。
- **readiness 口径**：summary 仍 **EVIDENCE 4（REL-01/REL-02/REL-06/GL11D-07）/PARTIAL 21/MISSING 1/ENV 4/BLOCKED 1/DEFECT 0**；release_gate_ready=false；Gate-L NOT_PASSED；1.0 未完成；无发布；**不写 C+2 release-ready/F-04 通过**；JSON 已加 `p8_update`/`lead_decision`。
- **API 回填（13:47）**：release `51250121568` completed/success（linux-full + windows-full success）；E2 CI `51249876607` completed/success（四 job；linux-full audit 1636/0/6/144/0；windows doctor 0/0）；check-runs/annotations 已入证据（REL-03/GL11D-07 更新；API 待回填项清除）。
- **F-04 余项进展（Lead 13:3x；`f04-windows-clean-vm-c2-persist-upgrade-2026-12-23.md`，`807e1c08`）**：持久重启 PASS（LastBoot 13:15:08/uptime 6.4min；E2+LLVM、doctor 0/0、build/hello、卸载零残留）；真实包升级/回滚 PASS（fix-482 E ↔ C+2 E2；同版本 0.1.0 非版本号升级；外部用户数据保留；卸载零残留；离线）；D16 观察（安装根 `my-notes.txt` → E-DOCTOR-MANIFEST；外部用户数据 doctor 0/0；非产品构建缺陷；交 P8/Lead）；**F-04 余项缩小为**：C+2 clean Linux VM（verify 进行中）、RHEL/Rocky（verify 进行中）、arm64、物理/真机、Inno 内部、硬断电/磁盘满（F-02）；F-04/F-03/F-02 仍 OPEN。

## 7. 恢复轮更新（16:15 pause lifted；29 FI + F-04 关闭证据复核）

- **29 FI（`verify-29fi-execution-plan-2026-12-23.{md,json}`）**：**EXECUTED_VERIFY 15 / PARTIAL 11 / NEEDS_MAINLINE 2（E01/E02，P0）/ NEEDS_DRILL 1（C03）**；**不写 29/29 通过**；不默认 waiver、P0 不 waiver。
  - **A 组 7/7 PASS**（`verify-fi-a-group-2026-12-23`）：篡改/截断/sums 篡改/旧 commit/SBOM 许可篡改均被检出；禁用内容 0；审计先于 VM 流程。
  - **Linux clean VM 子集**（`verify-fi-linux-vm-2026-12-23` + raw；第一轮 49 PASS/4 FAIL 均脚本 bug→fix 轮修正；硬断电早期/磁盘满/只读/损坏 manifest/回滚失败/数据 hash/标记/重复卸载/缺 LLVM）：**2 个真实 gap 交 Lead/P8**——**FI-FIND-01**（install.sh 不校验 payload 完整性：0 字节 lanc 仍 --force 安装；随后 version 无输出 rc0/doctor rc0；有效包恢复）与 **FI-FIND-02**（fresh 磁盘满留半装无 manifest；--uninstall/--force 拒绝；手工 rm 路径明确）→ F-02 余项；非本线改 dist。
  - **FI-B07 PASS**（`verify-fi-b07-rocky10-dnf-2026-12-23`）：Rocky 10.3 SELinux Enforcing + dnf 4.20.0 离线本地 rpm install/remove；E2+LLVM/doctor 0/0/SBOM/零残留/用户文件/AVC=0。
  - **待（不默认 waiver）**：E01/E02 P0（主线/H3 22:00）；C03 抓包；Windows clean VM 注入（Lead/用户）；物理/arm64/真实断电（ENV_BLOCKED/用户签）；Inno 内部（限制）。
- **F-04 = CLOSED_WITH_LIMITATIONS**：用户签核 + **independent P9 `8c4550f3` 最终复核**（非全过；限制 7 项保留）；记录 §1.4 已由 Lead `c2ba40e0` 更新为“Linux 子集已做（含 gaps）；Windows/物理/安装后期未做”；verify 证据复核 `verify-f04-closure-evidence-review-2026-12-23.md`（证据存在/一致/限制逐项；不代签）；**F-03 保持 OPEN**。
- **Lead 处置（`c2ba40e0`）**：**FI-FIND-01 阻断/P1-or-P0-candidate 待 independent（P10）定级**（不写“非 P0”轻放）；**FI-FIND-02 F-02**；待修已登记（repair owner；修复后 clean VM 复测）；**verify 待命**：repair 到位复测 FI-FIND-01/02；Linux 后期中断（可选/排期）；C03 抓包（排期）；Windows clean VM FI 批次（Lead/用户）；E01/E02 P0（主线/H3 22:00）。
- **readiness 口径**：**EVIDENCE 4 / PARTIAL 22 / MISSING 0 / ENV 4 / BLOCKED 1 / DEFECT 0**；release_gate_ready=false；Gate-L NOT_PASSED；1.0 未完成；无发布；C+2 冻结 E2；非 release-ready；C/C+1/C+2 归档不动；B5 不入；**不写 release-ready/F-04 全过/29 例通过**。

## 5. 边界/待回填

只读审计 + 归档 + 宿主 env 代理 smoke；clean Win11 由 Lead（VM；离线）；Inno 内部未直接读；API 匿名 rate limit（12:54–13:46）：release jobs/run、E2 CI check-runs 待回填（release 状态以 provenance + Lead 确认为准）；C+2 候选未冻结收口；不写 release-ready/F-04 通过；Gate-L NOT_PASSED；1.0 未完成；无发布；P0 不 waiver。

## 8. 17:35 开工 + P10 定稿后更新（verify；2026-12-23 17:5x–18:xx）

> 触发：用户 17:35“暂时就先这样。开始动工”（清单冻结/HOLD 解除）；independent P10 **定稿**（FI-FIND-01 P0/IR-31、FI-FIND-02 P1/IR-32、IR-30 closed、IR-33 收窄）；C03 已执行；repair-485 修复侧完成待交付。更新方式：`scripts/verify-readiness-p10-overlay.py`（增量 overlay；原 31 项状态不变；生成脚本 `verify-c2-readiness.ps1` 基线待同步）；备份 `verify-release-readiness-2026-12-23-c2.json.pre-p10.bak`（不入库）。

- **summary（更新后）**：**total 33；EVIDENCE 4 / PARTIAL 22 / MISSING 0 / ENV_BLOCKED 4 / BLOCKED 1 / NOT_RUN 0 / DEFECT 2**；`release_gate_ready=false`；**不写 C+2 release-ready/F-04 全过/29/29；P0 不 waiver；L2**。
- **DEFECT 2（新增）**：**REL-08 = FI-FIND-01（D01）P0/IR-31 OPEN**（C+2 旧 install.sh 升级/回滚不校验 payload；0B bin/lanc --force rc0；version/doctor 无输出 rc0 → 静默损坏安装；P10 定稿 P0；阻断；不 waiver）；**REL-09 = FI-FIND-02（B08）P1/IR-32 OPEN**（Linux fresh ENOSPC 半装无 manifest；--uninstall/--force 拒绝；F-02/F-03；不 waiver）。**C+2 含旧 install.sh → 不可 release-ready/发布阻断；C+3 待 Lead/用户定；修复→clean VM 复测→P11；C+2 E2 保留为缺陷/证据候选，不静默改；C/C+1/C+2 归档保留；B5 不入**。
- **F-04/F-03/F-02**：**F-04 = CLOSED_WITH_LIMITATIONS 不变**（用户签核+P9；非全过；限制 7 项）；**F-03 OPEN**；**F-02 余项 OPEN**；F-03 不随 F-04 关闭；IR-30 → CLOSED_BY_REVIEW（P10 定稿）；IR-29 OPEN；IR-33 收窄（readiness 已反映 2 gaps；F-04 记录 L27/L44 残余由 Lead 同步）。
- **29 FI**：**EXECUTED_VERIFY 16 / PARTIAL 11 / NEEDS_MAINLINE 2（E01/E02 P0）/ NEEDS_DRILL 0**；**C03 已执行**（`verify-c03-runtime-capture-2026-12-23.{md,json}` + raw + static audit；PASS 限定；网络可用+filter-dump pcap+ss 1s；外部流量仅 Ubuntu OS 后台 snapd/DNS/NTP 并归因；ss 无 lanc/install 套接字、无非回环非监听；静态 install.sh 0 URL/lanc 0 URL；**不宣称绝对零外连**；非 P0）；仍**不写 29/29**；E01/E02（主线/H3 今晚 22:00）、Windows 注入（Lead/用户）、物理/arm64/真实断电、Linux 后期中断（可选）待。
- **repair-485**：修复侧完成（payload 校验/自检/回滚校验/ENOSPC 清理/`--uninstall --force`/`--clean-partial`；fixtures 57+70；真实 C+2 tar 22/0；WSL）；**未交付/未提交**；verify clean VM 复测待做（**真 220MB loop ENOSPC**、截断/0B payload 拒绝、有效包回滚回归、半装清理/卸载）→ 写 `verify-fi-fix-retest-*`；不把 WSL 结果当 clean VM 复测。
- **FI-FIND-01/02 clean VM 复测（18:0x–18:11）**：**19/19 PASS**（`verify-fi-fix-retest-2026-12-23.{md,json}` + raw；repair-485 `install.sh` 快照 `38645def…`；离线 VM；真 220MB ENOSPC；损坏 payload 拒绝/不静默损坏/回滚回归/半装 `--uninstall --force`/`--clean-partial` 清理；零残留）→ 支撑 IR-31/IR-32 修复复核；**C+2 仍含旧 install.sh → DEFECT 2 保持/发布阻断；C+3 待定；F-02/F-03 不关闭；不写 29/29、F-04 全过、C+2 release-ready；P0 不 waiver；L2**。
- **repair 交付/ C+3 推进（18:1x）**：repair-485 **`28cecbb6`** 已提交，`install.sh` sha256 `38645def…` 与复测快照一致 → 19/19 PASS 对应交付版本；Lead 决定推进 **C+3 = C+2 E2 + repair-485 28cecbb6（不纳入 B5；C/C+1/C+2 归档保留）**。**C+2 仍含旧 install.sh → DEFECT 2/发布阻断保持；C+3 未构建、不得写 release-ready**；C+3 需：E3 身份/证据 → 重打 9 项 → Strict/audit/WSL rpm/归档/provenance → clean VM C+3 复测（FI-D01/B08 主链）→ independent P11；P0 不 waiver；L2。
- **E01/E02（B5-R25 `b7ed0596`；candidate E2）**：**E01 → EXECUTED_VERIFY**（conformance ok 15/0/0；108+118=226；target_runs=15；H2 8/12/6/5；probes 8/0；grammar 5/0；elf_repro equal；verify 复核 JSON ✓）；**E02 → PARTIAL**（cargo 1747/0/6；H1 120；H2 30；fuzz smoke 2000/1000/500；**H3 8h 今晚 22:00 待**）；**29 FI：17/12/0/0**；仍**不写 29/29**；B5 不入 C+2/C+3；P10/P11 定最终。
- **C+3 推进（D114）**：E3 `f989ef49` 已建/push（candidate-c3；E2+repair-485；无 B5/crates/CI）；10 项一致集/Strict/audit/clean-SDK/WSL rpm/clean VM/readiness/P11 **待 release 资产**；工具就绪（10 项 Strict 干跑 OK；`verify-c3-10-consistency.py`；`verify-c3-runbook`；WSL smokes 57/70 ALL PASS）。**警示**：push run `51306861276`（main@`28cecbb6`，含 B5）completed/success → dev-latest 现为 main@28cecbb6 的 9 项，**非 C+3、不使用**；C+3 只认 `workflow_dispatch` ref=`candidate-c3`/head `f989ef49`；C+3 以归档 `candidate-c3-f989ef49` 为载体。
- **C03/多窗口**：C03 非 P0；OS 后台流量如实记录；不以此代替 FI-FIND 修复/Windows 批次。
- **结论**：P10 定稿后 readiness 已反映 2 gaps（DEFECT 2）；**C+2 仍非 release-ready/发布阻断；C+3 待定；不写通过/发布；P0 不 waiver；L2**。

---

## Post-P11 更新：E4 / IR-36 / IR-37（2026-12-23 20:2x；verify）

- **C+2 仍缺陷候选（本文件 DEFECT 2 保留）**；**IR-36**：C+2 归档/audit/fixtures a01/a02 `SHA256SUMS` 在 18:23:25–20:07:36 被 repair-487 干跑经 NTFS 硬链改动（verify 未写；18:20 干跑 temp 副本），Lead 20:07 还原 514B/5 行 `88ff6f05…`、打断硬链；verify 20:1x 复核：ARCHIVE 9/9 bad=0、Strict OK/0、sums 5/5+3/3、provenance 一致、硬链仅自身、c3sim 已删；a01/a02 副本复跑 A01/A02 检测成立；**C+2 归档/fixtures 后续只读**；详见 `verify-ir36-c2-archive-recheck-2026-12-23.*`。
- **c3_progress 的 E3 记录为历史（E3 `f989ef49` 作废）**；现行 C+3 = **E4 `9b504a93`**（D115/D116/D117；D116 本地重打归档 `candidate-c3-9b504a93`；10 项/审计/clean VM 19/19；P11 `b831db43` 复核通过；**IR-31/32/33/34 CLOSED_BY_REVIEW**；IR-35 OPEN；IR-36 已还原+复核；IR-37 已更正；**C+3 未冻结/未 release-ready/未发布**，冻结待 IR-37/P12）；JSON `c3_progress`/`legacy_E3_history`/`ir36_note`/`p11_update` 已更新；**本文件 counts/DEFECT 2 不变**。

---

## Windows clean Win11 C+3/FI 归并 + D119 冻结候选 + P12（2026-12-23 20:3x；verify）

- **Windows clean Win11（Lead `61876013`；`winfi-c3-windows-2026-12-23.*`；verify 复核 `verify-winfi-c3-review-2026-12-23.*`）**：`Man-F04-Win11-BIOS`（Win11 LTSC 26100；user `man` 非管理员；同一 VM 清理 baseline **非全新快照**；在线未抓包）。**C+3 full PASS**（E4/LLVM 23.1.7；doctor 0/0；new/check/build/hello 0）；**portable PASS**（slim 预期 doctor 1/3）；**Inno C+2→C+3→C+2→C+3 升级/回滚 exit0**（C2/C3/C2/C3；doctor 0/0）；**B05/B08（文件占位 exit4 无半装；非真磁盘满/ACL）/B09（缺失→重装修复）/D03（安全卸载+损坏 manifest 未告警观察）/D04 PASS（限定）**；B01/B02/B03/E03 **PARTIAL**；**D01/B04 未跑**；B10 未复跑。**verify 只读复核 raw（未重跑 Win11）**；raw 与 Lead 声明一致。
- **29FI 归并**：B05/B08/B09/D03/D04 → **EXECUTED_VERIFY**；**29 例 = 22 EXECUTED_VERIFY / 7 PARTIAL / 0 / 0**（B01/B02/B03/B04/D01/E03/E02 仍 PARTIAL）；**不写 29/29**；P0 不 waiver。
- **readiness**：C+3 计数 **4/24/0/4/1/0 不变**（REL-07 PARTIAL：Windows 批次已并入；余 E02-H3、B01/B02/B03/B04/D01/E03、IR-35、物理/arm64/真实断电、Windows 注入）；C+2 readiness **DEFECT 2 保留 + IR-36 注**。
- **P12 `7cb9debe`**：IR-36/IR-37 **CLOSED_BY_REVIEW**；IR-35 **OPEN**；P11 FI 闭合仍成立；C+3 未受 IR-36 影响。
- **D119（`61876013`；`candidate-c3-freeze-2026-12-23.md`）**：**C+3 冻结为候选**（E4 `9b504a93`；归档 `candidate-c3-9b504a93`；D116 本地重打/`run_id=local`/未上 dev-latest/无签名）；**非 release-ready/未发布；发布由用户；当前不建议发布**；冻结携带 IR-35 边界/D116 声明/IR-36 事件/残余限制。
- **IR-35 仍 OPEN**：非 GHA/本地重打、同机构建；Linux musl 交叉+C+2 LLVM；C+3 Rocky/RHEL/Fedora 未复测；clean-SDK env 代理；full zip 反斜杠；非全新快照/在线未抓包；版本夹具/D01/B04/E03 注入未做；B10 未复跑。F-04/F-03/F-02 不因此关闭。
- **P13 按需**：IR-35 边界/Windows WinFi 复核/C+3 冻结；verify 证据 `verify-winfi-c3-review-2026-12-23.*`、`verify-29fi-execution-plan`（22/7/0/0）。
- **P13（`f8811bdb`）**：Windows clean Win11 FI 审阅通过（限定）；**IR-38 [P2] OPEN**（D03 损坏 manifest 后 version/doctor 未告警；Linux/C+3 clean VM 复现待）；IR-35 OPEN；C+3 冻结候选（D119；非 release-ready/未发布；发布由用户；当前不建议发布）；29FI **22/7/0/0**；C+2 保留 DEFECT 2 + IR-36 注不变。
- **D121 用户发布冻结**：设计彻底完成前不发布/不上传 C+3/不对外宣告可用；C+3 仅内部冻结候选；C+2 保留缺陷候选（DEFECT 2 不变）；收口继续；解除需完成+用户同意。
- **D124（最终口径；承 D121–D123）**：只停 GitHub Release（其他 GitHub 正常上传）；内部测试包仅本地；C+3 内部冻结；C+2 保留缺陷候选（DEFECT 2 不变）；dev-latest=R27 历史不新增、不删/不私有化；正式发布待全清单+全测试+用户同意；收口继续。
- **IR-38 Linux 复现**（`verify-ir38-linux-d03-repro-2026-12-23.*`）：跨平台确认 doctor/version 不告警；Linux 安装器 fail-closed；Windows Inno 卸载安全；IR-38 仍 OPEN（P2；不阻断）。
- **D125/D126**：彻底弄完前不上传 Release 包；release.yml 已停（`56b9f52b`）；其他 GitHub 正常；内部包仅本地；dev-latest=R27 历史不新增；正式发布再恢复；C+2 保留缺陷候选（DEFECT 2 不变）。
- **H3 8h 完成（2026-12-24；verify 复核 `verify-h3-overnight-c2-2026-12-24.*`）**：C+2 `be292d70` worktree；5639/5639/0；5 指标预算内；200-deep exit=1 允许负例；E02 建议 EXECUTED_VERIFY；IR-24 建议 CLOSED_BY_REVIEW（带限制；待 P15/Lead）；**C+2 保留缺陷候选（DEFECT 2 不变）**；29FI 23/6/0/0；H3 不关 IR-29；P0 不 waiver；L2。
