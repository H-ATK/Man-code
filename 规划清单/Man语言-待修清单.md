# Man 语言开发 · 待修清单（修复 AI / 支线；2026-12-23 17:35 开工；清单冻结）

> **2026-12-24 D174 当前**：全体 AI 暂停（优化线已按用户 D174 停止；恢复需用户明确指令）；**优化要求已按用户 D174 从设计清单删除、不优化；默认 release/兼容性不变**；D171 A：BOMB-01 = 1.0 全清单；C+4 内部候选已构建/归档（非 release-ready；Linux clean VM/final acceptance pending）；恢复后主线先审计已写完的，再推 R23；本文件以下 FI/C+3/F-02/F-03 等为 2026-12-23 快照，当前状态以 `HANDOFF.md`/`AGENTS.md`/manifest 为准。



> **发布冻结（D124/D125；用户 2026-12-23）**：Man 语言彻底弄完（1.0 全部设计清单+全部门+全部测试/验收+用户明确同意）之前**不上传 Release 包**（不建/不更新 GitHub Release/dev-latest/pre-release/Assets）；内部测试包仅本地；其他 GitHub 正常。

> **17:35 用户“暂时就先这样。开始动工”：HOLD 解除、清单冻结；修复 AI 恢复，先领 FI-FIND-01（P0）/FI-FIND-02（P1）；修后 verify clean VM 复测→C+3。** 当前状态以 `AGENTS.md`/`HANDOFF.md`/`规划清单/Man计划总览-2026-12-23.md` 为准。
> 许可证：**MITNC-1.0（MIT + NO CLAUDE，SPDX `LicenseRef-MITNC-1.0`）**；source-available，不是 OSI 开源/FSF 自由软件；排除 Anthropic。
> 历史/已修项见 `docs/l6/repair-index` 与 git；本文件只保留当前待修/阻断。

## 规则（修复 AI）

- 先读 `AGENTS.md`、`HANDOFF.md`、`三环`/总览、本文件；只做本清单列出的修复/支线；不抢主线 P0、不碰主线 WIP/待修以外代码；**不派修复子智能体、Lead 不直接改 Man 代码**。
- 主线跑全量门/precheck 时只读待命：不跑 Cargo/不改共享文件/不提交；门结束再恢复（D91）。
- 共享文件写前抢 `C:\Users\20823\Desktop\Man本地文件\ai-write.lock`；只 `git add` 自己明确拥有文件；不 `git add -A`；不 force/reset/clean；不替主线提交/回滚；push 只 `main`；不 force。
- 一轮一提交/一验证；定向测试 + 必要 precheck；不启动第二套全量门；轮末只清自己启动的进程/孤儿（按 PID/命令行，不全局按名杀）。
- 候选 C=`b1d569b8`/C+1 E=`6881e9a3`/C+2 E=`be292d70` 已冻结；修复不得静默改候选/归档；C+2 含 install.sh 缺陷，**不可 release-ready；C+3 待 Lead/用户定**。
- 已修项立即删除（历史在 git）；停止规则：窗口缓存 > 900M token 即停并交接。

## 当前状态（HOLD）

- **F-01**：CLOSED_BY_REVIEW（元数据；C 历史无 SBOM/审计 self-consistency 限制保留）。
- **F-04**：**CLOSED_WITH_LIMITATIONS**（用户签核 + independent P9 `8c4550f3`；非全过；物理/arm64/Inno 内部/硬断电/磁盘满/同 VM 无快照/RHEL 9 不支持/C 历史限制）；**F-03 不随之关闭**。
- **F-03 OPEN；F-02 余项 OPEN**（F-02 余项、FI-FIND-01/02、H3、29 FI、P0、IR-22/29/33、independent/Lead 签核）。
- **29 FI**：EXECUTED **16**/PARTIAL 11/NEEDS_MAINLINE 2（E01/E02 P0）/NEEDS_DRILL **0**；C03 17:51 限定 PASS；A 7/7；Linux 子集；B07 dnf PASS；**非 29/29**；E01/E02 证据 17:58 已出、需 H3/未关。
- **P10 定稿（`59b643d5`）**：FI-FIND-01 **P0**（IR-31 OPEN）；FI-FIND-02 **P1**（IR-32 OPEN）；IR-33 P2 文档/readiness 一致性；IR-30 → CLOSED_BY_REVIEW（P10 草案；文档已补；待定稿落库）；IR-29 OPEN；F-04 不变；**C+2 含 install.sh 缺陷 → 不可 release-ready/发布阻断；repair→clean VM 复测→C+3→verify/independent P11**。
- **H3**：未启动；原 22:00 排期取消（job 未运行/已取消）；待清单完成+开工后重排；IR-24 OPEN。
- **readiness c2**：4/22/0/4/1/0；REL-07 PARTIAL；DEFECT 0 **尚未反映 FI-FIND-01/02 与 IR-31/32/33**；HOLD 后 verify 更新（不写 29/29/F-04 全过/C+2 release-ready）。
- **P0 不 waiver；无发布；Gate-L NOT PASSED；1.0 未完成；L2。**

## 当前待修（HOLD 暂缓；开工后按用户/Lead 派单）

- [ ] **FI-FIND-01（P0/IR-31；D01；阻断；C+2 不可 release-ready；repair-485 已提交 `28cecbb6`；19/19 PASS 对应交付 hash；待 C+3+P11；owner=repair）**：`install.sh` 升级/回滚不校验 payload；旧包 `bin/lanc` 截 0 字节仍 `--force` rc0；`lanc --version`/doctor 无输出 rc0 → **静默损坏安装**；有效包 `--force` 可恢复；tar 级损坏已捕获。**修**：安装/升级/回滚前/后校验 payload（哈希/大小/可执行自检），失败 fail-closed、不写半状态；clean VM 复测；证据保留 `b680d0de`；交 independent/Lead。 **485 修复侧完成**：`dist/linux/install.sh` 加 `verify_package_payload`（manifest files 的 path/bytes/sha256 + 必须含 bin/lanc；失败 rc1、旧安装不动）+ 复制后 `verify_installed_tree`（sha256 + 安装的 `lanc --version` 自检）+ 回滚恢复树校验（不符→`AUTOMATIC RESTORE FAILED` 且保留备份/work）+ 状态机；smoke `install-smoke` 57P/0F、`install-upgrade-smoke` 70P/0F（新增 1b/5c 等）；旧 installer 对照 15F/13F；真实 C+2 tar WSL 22P/0F（0B lanc `--force` 拒绝且旧安装完整；有效包恢复）；证据 `docs/l6/repair-485-fi-find-01-02-install-sh-2026-12-23.md`。**剩**：verify clean VM 复测（真 ENOSPC/FI-D01/B08 口径）→ independent/Lead 复核 IR-31 → **C+3 候选决策/重建**（Lead/用户；C+2 含旧 install.sh，不静默改）。 **486 确认**：交付 commit `28cecbb6`；`dist/linux/install.sh` sha256 `38645def84d79e5476d32696fb871fb8a3419ebc6a94e2e71ed9c2cd2fb382a1`（33,373B）与 verify clean VM 复测快照 `install-new.sh`（`38645def`）逐字节一致；verify 19/19 PASS（`6f169526`）；待 **C+3（D114 第 10 资产）** + P11。 **491**：C+3/E4 本地归档已备（`Man大文件\candidate-c3-9b504a93`；交付 install.sh 仍 `38645def…`）→ 待 verify clean VM（E4 tar+交付 installer）→ P11。
- [ ] **FI-FIND-02（P1/IR-32；B08；F-02；repair-485 `28cecbb6`；19/19 PASS；待 C+3+P11；owner=repair）**：Linux fresh 安装 220MB 磁盘满 ENOSPC rc1 但留半装（无 manifest）；`--uninstall`/`--force` 拒绝 "Refusing to guess..."；恢复=手工 rm -rf。**修**：fresh 失败清理/事务化/半装可安全卸载或显式修复命令；clean VM 复测。 **485 修复侧完成**：fresh 失败 `cleanup_fresh`（删本次 `$libdir`/`$bindir/lanc`/创建目录/空 root/profile 块；用户文件保留；消息+残留提示）；半装（无 manifest）plain `--uninstall` 仍拒绝并给指引 → `--uninstall --force` / 新别名 `--clean-partial` 显式清理（产品路径外用户文件保留）；`ulimit -f` 复制失败（≈ENOSPC）→无半装；真实 C+2 tar 半装强制清理 PASS；证据同 485。**剩**：verify clean VM 真 ENOSPC 复测 → independent/Lead 复核 IR-32 → C+3。 **486 确认**：交付 commit `28cecbb6`；`dist/linux/install.sh` sha256 `38645def84d79e5476d32696fb871fb8a3419ebc6a94e2e71ed9c2cd2fb382a1`（33,373B）与 verify clean VM 复测快照 `install-new.sh`（`38645def`）逐字节一致；verify 19/19 PASS（`6f169526`）；待 **C+3（D114 第 10 资产）** + P11。 **491**：C+3/E4 本地归档已备（`Man大文件\candidate-c3-9b504a93`；交付 install.sh 仍 `38645def…`）→ 待 verify clean VM（E4 tar+交付 installer）→ P11。
- [ ] **F-02 余项**：Windows clean VM FI 批次（B01 交互 UAC、B02/B03 版本夹具 0.1.0↔0.1.1、B04/B05/B08/B09/D01/D03/D04/E03）；硬断电/磁盘满（Linux 子集已做；Windows/物理/后期未做）；Inno 内部未读；arm64 clean VM；物理/真机/air-gap（ENV_BLOCKED，用户签）；**C03 抓包窗口**；Linux 后期中断补测（可选）。
- [ ] **F-03 收口**：**FI-FIND-01/02 已修复 + verify clean VM 19/19 PASS（485/486；`28cecbb6`/`38645def…`）**；**C+3/E4 本地归档已备（491；`Man大文件\candidate-c3-9b504a93`；D116）→ 待 verify clean VM/P11/Lead 冻结** + independent/Lead 复核 IR-31/IR-32；另：F-02 余项（Windows clean VM FI 批次/硬断电→Windows 磁盘满/后期、Inno 内部、arm64、物理/真机、C03、Linux 后期中断）、H3/IR-24、29 FI 剩余（E01/E02 P0 主线/H3、C03）、IR-22/29/33、independent+Lead 签核；不写全关。
- [ ] **IR-29（P2；D16/F-02 口径）**：F-02 Inno smoke 的“安装根用户文件保留”与 D16 `E-DOCTOR-MANIFEST` 对齐（改外部用户数据/显式预期 D16）或书面接受；非构建缺陷；不阻断 F-04/F-03。
- [ ] **temp hygiene/§18.8 余项**：临时目录卫生余项；§18.8 外部环境（Windows 交互/升级、arm64、网络隔离、Inno 内部等）待环境/用户；不写未做通过。
- [ ] **C+3 流程（D114）**：C+3=C+2 E2+repair-485（无 B5）；**install.sh 第 10 个资产（9→10）**+SHA256SUMS/provenance/归档/audit；repair 重打 → verify clean VM 用交付 installer 复测/Strict/audit/readiness → independent P11（IR-31/32 闭合条件）→ Lead 冻结；不改 C/C+1/C+2 归档/候选；不写 release-ready/发布。 **485 已交付**：`dist/linux/install.sh`（payload 校验/清理/回滚校验/强制清理）+ `install-smoke.sh`/`install-upgrade-smoke.sh`（fixtures 带 files 哈希 + 新用例）；verify clean VM 复测可用 `dist/linux/install.sh` + C+2 Linux tar（或 C+3 重建）；C+3 由 Lead/用户定；**不改 C/C+1/C+2**。 **486 状态**：verify 已建 `candidate-c3`=E3 **`f989ef49`**（base E2+repair-485；无 B5/crates/CI）；verify 10th-asset 工具 dryrun OK；修复侧仿真（C+2 8 资产+install.sh→`SHA256SUMS` 6 行/audit `-Strict` findings=0/provenance assets=9/sums_ok/unlisted=0/归档 10 项）PASS；`dist/c3_postprocess.ps1` 已备并干跑 PASS（`docs/l6/repair-486-*`）；**release 触发 + dev-latest 第 10 项上传需 token（Lead/用户；修复侧无 gh/token；main run 541 为 `28cecbb6` 非 C+3）**；E3 9 资产就绪后即 post-process+归档 → verify clean VM 用交付 installer → P11。 **487 干跑**：`dist/c3_postprocess.ps1` 已备并干跑 **PASS**（C+2 8 资产+install.sh→SHA256SUMS 6 行/audit `-Strict` 0/provenance assets=9/sums_ok/归档 10 项+ARCHIVE-SHA256+README；`docs/l6/repair-487-*`）；**仍阻塞于 release 触发+第 10 项上传需 token（Lead/用户）**；E3=`f989ef49` 已备。 **488 请求**：需 Lead/用户 token 触发 `candidate-c3` release 并上传第 10 项（`docs/l6/repair-488-c3-release-request-2026-12-23.md`；修复侧无 gh/token；待 run 543 main 结束后 dispatch E3）。 **D115/E4（18:5x）**：**E3 `f989ef49` CI 红（checks.rs install 夹具无 manifest.files）→ E3 作废**；C+3 候选/release head=**E4**=E3+仅 `crates/lanc/tests/checks.rs` test-only 夹具 hunk（来自 `b7ed0596`；无 B5 产品/其他 crates/CI）；`install.sh` 仍 `38645def…`；**E4 待 verify push 且 CI 绿后**才触发 release（ref=candidate-c3，head=E4；不得用 E3）；修复侧同步见 `docs/l6/repair-489-e4-update-2026-12-23.md`。 **490 E4 预核（只读 PASS）**：E4=**`9b504a93`**（candidate-c3；父 E3）；E4 vs E3 仅 `crates/lanc/tests/checks.rs`（+82/−11）；E2→E4 17 文件（crates 仅 tests/checks.rs、无 CI/B5 产品）；install.sh E4=`38645def…`（=E3/485；E2 旧 `bd6cdfae…`）；CI `#1426`（head `9b504a93`）queued；**待 CI 绿→Lead/用户 dispatch ref=candidate-c3（head 必须 E4 `9b504a93`，非 E3）→ 9 资产→post-process+归档 `candidate-c3-9b504a93`→upload→verify clean VM→P11**；证据 `docs/l6/repair-490-e4-precheck-2026-12-23.{md,json}`。 **491 本地重打完成（D116；E4 CI run 51314533415 success 全绿）**：归档 `Man大文件\candidate-c3-9b504a93`（10 项 + ARCHIVE-SHA256/README/LOCAL-BUILD/日志：E4 tar/full/portable/Inno/deb/rpm + 交付 install.sh `38645def…`；SHA256SUMS 6 行/SHA256SUMS-linux 4 行；provenance local_build=true/run_id=local/run_url 空/assets=9/items_total=10；audit `-Strict -ExpectCommit 9b504a93` findings=0；WSL smoke E4 tar+交付 installer：doctor 0/0、0B lanc --force 拒绝、hello、零残留）；**未上传 dev-latest（本地重打声明）**；**待 verify**（audit/Strict/clean-SDK/WSL rpm/clean VM E4 tar+交付 installer；FI 19/19 主链；readiness/E4 gate/计数）→ **independent P11**（D116/D117/IR-34/IR-31/32）→ Lead 冻结；证据 `docs/l6/repair-491-c3-e4-local-rebuild-2026-12-23.{md,json}`。 **492 verify 产物级全过**：`verify-c3-10-consistency` pass=true/findings=[]（10 项、sums 6+4、install.sh `38645def…`、provenance/assets/hashes/flags、archive hashes）；`-Strict` OK/findings=0；`audit-packages` OK；clean-SDK inventory/runhello PASS；WSL rpm pass=23/fail=0；**clean VM（E4 tar+交付 install.sh）进行中**；待 clean VM → P11（IR-34/IR-31/32/D116/D117）→ Lead 冻结；证据 `docs/l6/repair-492-*`。 **493 完成通知/P11 索引**：`docs/l6/repair-493-c3-local-rebuild-completion-handoff-2026-12-23.md`（10 项/哈希/local-build/verify full audit：10-consistency PASS 14/0、Strict 0、audit-packages 0、WSL rpm 23/0/0、clean-SDK PASS；**clean VM 证据 `verify-c3-clean-vm-*` 待 verify 落库**；P11 核对索引/IR-34/IR-31-32/C+2 保留/残余限制）；**通知 verify/Lead/independent**（repo 文档+用户转达；本会话仅 root，无外部 AI 消息通道）；**C+3 未冻结/未发布**。 **494 修复侧收口**：clean VM 证据 `verify-c3-clean-vm-*` 待 verify 落库；P11 待 independent；冻结待 Lead/用户；修复侧无待修可动 → 按用户指示停止（`docs/l6/repair-494-window-close-2026-12-23.md`；若 verify/P11 指出修复侧问题则恢复）。
- 已关闭/移出：F-01（closed）、F-04（带限制关闭）、482 uuid.lib（已修/C+2 验证）、C+2 clean Win11/持久/升级回滚、C+2 clean VM 59/0/2、Rocky10 33/0/1、Fedora 28/0、C+2 clean-SDK/UUID 28/28、旧 F-03/F-04 资产/干净环境条目（已完成/已由 P9/P10 初步口径覆盖）；历史在 `docs/l9.5`/git。

## 不在本清单（主线/其他轨道）

- GL-11/GL-04/GAP-03/07/25/28–31、真机/性能/手册/dogfood/契约、编辑器/UI/驱动/Pure/嵌入式/兼容/包验证、D93–D111 设计/包/验证/兼容/嵌入式烧录：见 `三环`、`19`、各仓规划；不重复造列表。**服务器线路已删除（D108）；Xtensa Tier3 规划（D109）。**
- 独立评审 P10（FI-FIND 定级/IR-31/32/33/F-04-F-03/readiness）由 independent 负责；verify 只做验证/复测；Lead 落库。

## 指针

- 规则：`AGENTS.md`｜当前：`HANDOFF.md`/`Man计划总览-2026-12-23.md`｜Gate：`三环`｜决策：`设计文档/19`｜历史：`docs/l6/repair-index`、git
