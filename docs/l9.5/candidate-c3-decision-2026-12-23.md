# C+3 候选决定（2026-12-23 18:2x；Lead；承接 P10/FI-FIND）

> **状态：决定已下；C+3 未构建、未复测、未发布。** C+2 保持冻结 E2=`be292d70`，含旧 `install.sh`，**不可 release-ready/发布阻断**；C/C+1/C+2 归档保留、不静默改；**B5 不纳入 C+3**。F-04 带限制关闭；F-03/F-02 OPEN；P0 不 waiver；L2。

## 1. 背景

- repair-485 已提交 **`28cecbb6`**：`FI-FIND-01`（P0/IR-31，install.sh 升级/回滚 payload 校验缺失→静默损坏安装）与 `FI-FIND-02`（P1/IR-32，fresh ENOSPC 半装清理/事务化）修复；含 `dist/linux/install.sh`、`install-smoke.sh`、`install-upgrade-smoke.sh`、docs/l6/l7/待修/索引。
- verify clean VM 复测 **19/19 PASS**（`6f169526`），使用 **外部 repair-485 `install.sh` 快照 `sha256 38645def…` + C+2 tar**；独立评审核对 `28cecbb6` 的 `dist/linux/install.sh` blob sha256 = `38645def84d79e5476d32696fb871fb8a3419ebc6a94e2e71ed9c2cd2fb382a1`（33,373 bytes），交付版本与复测快照一致。
- **关键缺口（independent 预核）**：C+2 tar **23 entries 不含 `install.sh`**；C+2 的 9 项资产也不含 `install.sh`。若 C+3 只重打原 9 项，修复后的 installer 不在候选交付面；用户/后续 clean VM 拿到 C+3 仍可能用旧 installer → P11 无法判 IR-31/IR-32 交付面闭合。

## 2. 决定

1. **C+3 范围** = C+2 E2 `be292d70` + repair-485 `28cecbb6`（仅 install.sh/smokes/docs；**无 crates/CI/B5/新功能**；C/C+1/C+2 不静默改）。
2. **`install.sh` 交付方式：采用方案 (b)——新增 `install.sh` 为 C+3 第 10 个资产**：
   - C+3 资产集 = 原 9 项 + `install.sh`（**9→10 项一致集**）；`install.sh` 资产 sha256 必须等于交付/复测所用 hash（当前 `38645def…`；若 C+3 期间 install.sh 有变动→重冻结 hash + 重跑 FI-FIND 19/19 + 重新复测 clean VM）。
   - **`SHA256SUMS`/provenance/资产索引/归档/audit-packages/Strict 检查覆盖 10 项**；`install.sh` 必须可从候选归档/Release 资产直接取得；文档写清“tar + install.sh（第 10 项）”获取与校验方式；不得只写仓库路径/未纳入资产。
   - **tar 保持原结构**（不把 installer 塞进 tar，避免 payload manifest/自引用/校验链变动）；clean VM 复测必须使用 **C+3 交付的 `install.sh` 资产 + C+3 tar**（不是仓库工作树/external 临时路径）。
   - 备选 (a)/(c) 不采用：a 会把 installer 放进被 payload 校验的 tar，增加自引用/manifest/解包语义；c 只有文档路径+hash，交付面不闭合，P11 仍难判闭。
3. **C+3 验收/流程**：repair 重打 10 项资产 + 归档 + provenance → verify clean VM（C+2 基线、离线、安装/升级/回滚、FI-FIND-01/02 19/19 用交付 installer、`--clean-partial`、损坏载荷/ENOSPC、零残留）→ Strict/audit-packages/clean-SDK/WSL rpm/证据 → independent **P11**（重点核 `install.sh` 资产/tar 内/文档/provenance、10 项一致、复测 hash 对应、C+2 保留、无 B5、IR-31/IR-32 闭合意见）→ Lead 冻结/验收。**不写 29/29、F-04 全过、C+2/C+3 release-ready、Gate-L/1.0/发布。**
4. **C+2**：保留为缺陷/证据候选（含旧 install.sh）；**C+2 不可 release-ready/发布阻断**；C+3 若通过，C+2 仍保留不删；C/C+1/C+2 归档保留。
5. **F-02/F-03**：不因 C+3 自动关闭；F-02 余项、H3（今晚 22:00）、29 FI（16/11/2/0；E01/E02 待 H3/主线；Windows/物理/arm64 待）、P0/IR-22/29/33/签核；**F-03 保持 OPEN**。
6. **责任人**：repair（重打 C+3/installer 资产/provenance/归档）；verify（clean VM/Strict/audit/readiness/FI 复测/证据）；independent（P11）；Lead（冻结/决定/与用户）；用户（如需 C+3 发布/额外窗口）。

## 3. 风险/限制（P11 必列）

- clean VM 复测的残余：rollback 恢复树损坏负例仅 repair fixtures；D4 用户文件保留在 ENOSPC 下未在 clean VM 验证（fixture E 覆盖）；QEMU/VM 非真机；旧 installer 基线 `be292d70:install.sh`（`bd6cdfae…`）。
- install.sh 资产与 tar 分离：用户必须同时取得 tar + install.sh（第 10 项）；文档/下载/校验/SHA256SUMS/归档须清楚；漏取会让“装了旧 installer”风险回到用户侧——这是交付面/文档验收项，不是运行 bug。
- C+3 不改 C+2 tar 内容；若后续需把 installer 内嵌 tar，另立候选/方案。
- 不写“C+3 release-ready/已发布/IR-31/IR-32 已闭合”；只按 P11 证据判。

## 4. 构建路径与分工（2026-12-23 18:2x；verify 提议后 Lead 确认）

- **路径：GHA release 出 9 项 + post-process 第 10 项**（不改 `release.yml`/CI；D114 的“无 CI 改动”保持）：
  1. **verify** 在 `candidate-c3` worktree（base **E2 `be292d70`**）打 **仅 repair-485 delta**（`dist/linux/install.sh`=`38645def…`、`install-smoke.sh`、`install-upgrade-smoke.sh`、`docs/l6/repair-485-*`、l6/l7 证据）+ **E3 身份/证据 commit**；**无 crates/Cargo/CI/B5**；可 push 分支 `candidate-c3`（不是 main；不 force）；E3=release head。
  2. **Lead/repair** 触发 `candidate-c3` 的 release（`workflow_dispatch`）得 9 项资产（GHA/release.yml 原流程）；**post-process**：`gh release upload` 第 10 项 `install.sh`（hash 必须 `38645def…`；变则重冻结+重跑）→ 重建 `SHA256SUMS`（10 项）与 `release-provenance.json`（10 assets；`dist/provenance.ps1 -ArtifactsDir ...`）→ 归档 `candidate-c3-<E3>`（10 文件 + `ARCHIVE-SHA256`）。
  3. **verify** 下载 **C+3 交付 10 项**（不是工作树/GHA 9 项中间态）→ Strict `-ExpectCommit E3`/audit-packages/clean-SDK/WSL rpm → **clean VM：C+3 tar + 交付 `install.sh`**（记录两 hash）→ FI-FIND-01/02 19/19 主链/回归 + C+3 fresh/upgrade/rollback/uninstall/零残留 → 证据 `verify-c3-*`/readiness/29FI → P11 交 independent。
  4. **independent P11**：按 §2/P11 清单核 10 项一致集/installer 资产/provenance/10 项 sums/clean VM 交付 hash/C+2 保留/无 B5/IR-31/32 闭合意见/残余限制；**不代签、不写全过/发布**。
- **E3 身份/counts 口径**：base=E2 `be292d70`；E3 仅含 repair-485 delta + E3 身份/证据；**B5 不入**；C+2 gate/tests 计数（1749/0/6；tests 1753/ignored 6）**不变/以实测记录**；`candidate=C+3`；tar commit=E3；C+2 保留缺陷候选；**C+3 非 release-ready/未发布**。
- **工具/脚本**：如 Strict/audit/安装资产索引需为“第 10 项文本资产”做小改（如 `install-verify-artifacts.ps1`/归档脚本），属 **D114 收口工具变更**（非新功能/非 CI 流程变更），由 verify/repair 记录；不改 C/C+1/C+2 归档。
- **窗口/权限**：verify 无 gh/token → 只负责分支/E3/下载后验证/clean VM；release 触发 + 第 10 项上传 + sums/provenance 由 **repair/Lead**（需用户/repair 给 token 或执行）；Lead 协调；如 release 路径阻塞，退回“本地重打+归档”须另行告知 P11（但需显式声明，不静默换）。

## 5. E4 修订（18:5x）：E3 CI 红 → 仅补 test-only 夹具；C+3 候选=E4

- **发现**：candidate-c3 E3 `f989ef49` 的 CI（Linux-full cargo test + Windows Tests）失败于 `install_sh_installs_and_uninstalls`（`checks.rs:2357`：`manifest.json has no verifiable files/bytes/sha256 list`）——与 B5-R25 尝试1 同根因：repair-485 新 `install.sh` 要求 `manifest.json.files`（path/bytes/sha256），C+2/E3 测试树仍是旧夹具。B5-R25 `b7ed0596` 已在 main 修了 **test-only 夹具**（`crates/lanc/tests/checks.rs` 约 95 行：install 假包 manifest 真实 files/哈希 + sha256 stub；无编译器/运行时代码；R25 门 1771/0/6 + CI/release success）。
- **Lead 决定（D115）**：**C+3 候选/release head = E4 = E3 + 仅 `crates/lanc/tests/checks.rs` 的 test-only install 夹具 hunk（来自 `b7ed0596`）**。
  - 允许的例外仅此 test-only fixture；**不含 B5 编译器/运行时/产品代码、不含 CI/workflow、不含其他 crates 改动**；`E3` 作废（CI 红、不发布/不触发 release/不进 P11 交付）；`E4` 须 CI 全绿；`install.sh` 仍=`38645def…`（若变则重冻结+重跑 19/19+clean VM）。
  - E2→E4 diff = repair-485 delta（install.sh/smokes/docs/l6/l7/待修/acceptance）+ E3 身份/证据 + **仅 checks.rs test-only 夹具**；`crates` 其他零改动；无 B5 产品；C/C+1/C+2 保留；B5 不入。
  - 计数/标识：base E2 `be292d70`；E3 `f989ef49` → **E4 新 commit**；candidate=C+3；tar commit=E4；tests/gate 计数以 E4 实测/CI 为准（C+2 base E2 计数不变、不冒充 B5 1771）；E4 CI 必须 success；clean VM 以交付 10 项（E4 tar + 交付 install.sh）；归档 `candidate-c3-<E4>`；release/归档/10 项/Strict/audit/P11 按 D114。
- **流程**：verify 在 candidate-c3 上加 E4（仅 test-only hunk）、push（不 force、不改 main/C+2）、跑 CI 确认绿；**release 触发仍缺 gh/token（Lead/verify 无）→ repair/用户触发，或显式本地重打+归档（Windows full/Inno 需 GHA/用户/PS Direct）**；之后 10 项/clean VM/P11；**不得用 E3/CI 红/未交付资产做 P11 交付**。
- **P11 重点**：E4 diff 仅允许项；无 B5 产品/其他 crates/CI；CI success；tests 计数实测；install.sh hash；10 项/clean VM 两 hash；C+2 保留；残余限制逐项；不写 release-ready/发布。

## 6. E4 + 本地重打 fallback 授权（18:5x；无 gh/token；D116）

- **E4**：verify 已推送 `candidate-c3` = **`9b504a93`**（E3 + 仅 checks.rs test-only install 夹具 93 行；无 B5 产品/其他 crates/CI；E4 CI run `51314533415` 进行中，ubuntu 两项已 success，windows-latest/linux-full 待）。**E4 必须全绿才可用于 release/交付**；E3 红/作废；install.sh 仍 `38645def…`；E2→E4 diff 可核；计数 base E2 1749/0/6、tests 1753/ignored 6 不变（不冒充 1771）。
- **授权（D116；因 Lead/verify/repair 均无 gh/token、用户暂未提供）**：在 **E4 CI 全绿**前提下，启用 **D114 备选：本地重打 9 项 + post-process 第 10 项 install.sh + 归档 `candidate-c3-9b504a93`**：
  - 由 repair 本地构建 6 包（Windows full/Inno/portable、Linux tar/deb/rpm；如某类本机构建不可行→如实报 Lead/用户，不用 GHA 9 项/旧候选冒充）；`install.sh` 从 E4 `dist/linux/install.sh`（`38645def…`；变则重冻结+重跑 19/19+clean VM）。
  - 重建 `SHA256SUMS`（6 行，含 install.sh）/`SHA256SUMS-linux`（4 行，含 install.sh）；`release-provenance.json` **明确 local-build 语义**（`commit=9b504a93`/E4；**无真实 GHA run id → `run_id=local`/null 并注明**；`is_signed=false`、`is_release=false`、`sums_ok=true`、assets=10、unlisted=0；不冒充 GHA dispatch；P11 按“已声明本地重打”审）；归档 10 项 + `ARCHIVE-SHA256`/README/日志；tar manifest.commit=E4；无 B5；C+2 保留。
  - **P11 硬性口径（D115）不变**：只认 E4；E3/CI 红/未交资产、R25/main runs、GHA 9 项中间态、工作树不用于交付；本地口径须在 P11 报告显式声明（run id/来源/证据差异）；clean VM 用 **E4 tar（交付归档）+ 交付 install.sh**（两 hash）；verify 10 项/Strict `-ExpectCommit 9b504a93`/audit/clean-SDK/WSL rpm/clean VM；independent P11；不写 release-ready/发布。
  - **若用户随后提供 token**：可改走 GHA `workflow_dispatch` ref=candidate-c3/head=`9b504a93`（E4 绿）；两路径不得混用同一归档/证据；以实际交付声明为准。
- **Windows FI**：仍由 Lead/用户（PS Direct 权限受限）；如 repair 本机构建 Windows 包需 PS Direct/用户，请如实报。H3 22:00；E01/E02 17/12/0/0；C+2 保留；F-04/F-03/F-02 不变；P0 不 waiver；L2。

## 7. E4 身份/计数/CI 证据口径（19:0x；D117；不新增 E5）

- **E4 head 固定 `9b504a93`，不再加 E5 commit**（independent/Lead 一致：避免移动 head）。
- **已知事实**：`candidate-c3` @E4 的分支 `manifest.json`/`candidate-c3-gate` 仍是 E3 期（manifest.commit=be292d70；candidate_c.status 写 E3；c3_note E3；counts 仍 C+2 base 1753/6/1747/1749），E3→E4 仅 checks.rs test-only 无 E4 证据 commit。**不改分支 head**。
- **决定（IR-34 候选 P2，声明解决）**：E4 的身份/计数/CI 以以下“E4 覆盖证据”为准，并在 P11 报告显式记录：
  1. **E4 CI** run `51314533415` 结果（全绿是前提；记录各 job、ubuntu/windows/linux-full、实测计数；E4 CI 若红→不得重打/release/交付）；
  2. **归档 README/日志/构件**：`candidate-c3-9b504a93` 的 10 项、`ARCHIVE-SHA256`、README 明确 “E4=`9b504a93`；branch manifest/gate 为 E3 期；E4 身份/计数以本归档/CI/main 声明为准；E3 作废”；local-build 日志含 host/命令/时间/installer hash/6 包构建；
  3. **local-build provenance**：commit=E4、run_id=local/null、is_signed=false、is_release=false、sums_ok=true、assets=10、unlisted=0、installer sha256=`38645def…`；`tar manifest.commit=E4`；**不冒充 GHA/不伪造 run_url**；
  4. **main 文档**：D115/D116/D117 + verify `candidate-c3-e4-gate`/readiness + independent P11 IR-34 条目；计数用 E4 CI/实测，不假定 1753/1749、不冒充 1771；
  5. P11 若判 IR-34 P2（E4 身份/分支 manifest 与 head 不一致），按声明/证据评估，不改 E4 head、不因此自动阻断（非产品缺陷；但必须闭环声明）。
- **链路口径**：E4 为 release/candidate head；E2/E3 为祖先；B5-R25（b7ed0596/c5f02341/28cecbb6）非祖先；E3 CI 红作废；E4 CI 绿后本地重打 10 项；C+2 保留；无 B5；不写 release-ready/发布。
- **若 E4 CI 红**：修 test-only 夹具需新 head（E5）—届时另行 Lead 决策；**当前优先等 E4 CI 结果**，不提前重打/归档。
