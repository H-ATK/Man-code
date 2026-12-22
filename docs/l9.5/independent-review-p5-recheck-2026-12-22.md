# 独立评审 P5 targeted 只读复核（task-18；2026-12-22 20:3x）

> 角色：独立评审 AI `independent-review`（L2 只读；候选 C 未冻结；不做全量复评）。
> 范围：① F-03 本地 Windows 候选集污染/F-01；② Linux full 第 7/8/9 跑、观察期退出、skip/count 审计、IR-05/IR-15；③ 候选 C 条件；④ F-02 473/474/475；⑤ F-05/476/B4-R8/M-01。
> 本次新增独立手段：**匿名 GitHub API 只读核对**（run/运行结论、jobs/步骤、check-run 注解、artifacts 列表、dev-latest release assets/digest；artifact zip 下载 401 需认证）。未改被审对象；未跑 cargo/check/QEMU/VM/构建/安装器；未抢锁；只写 `docs/l9.5/independent-review-*`。
> 结论不变：**Gate-L NOT PASSED；1.0 NOT COMPLETE；NOT READY TO RELEASE；P0 不 waiver；L2 保持；候选 C 未冻结/未就绪；不宣告候选 C/Gate-L/发布。**

---

## 0. 结论摘要（P5）

- **F-03 本地 Windows pre-audit 已失效（污染事件；新增 IR-20 [P1]）**：`dist/out` 真候选 Inno（85.56MB/`788f5538…`）**缺失**，被 **2.01MB 夹具** `ManLang-Setup-0.1.0-x64.exe`（2,104,303B/`eb2f7d9b…`）与 `ManLang-Setup-0.1.1-x64.exe`（2,104,309B/`bf70cc40…`）替换；`SHA256SUMS` 仍为 19:32 旧（列旧真 Inno hash）→ 不一致；`Man大文件\构建产物\...\dist-out` 同步被污染；全盘未找到 >50MB 真 Inno 备份；**`dist/stage` 已恢复 448/0（本评审独立 `-Strict` OK）**；full/portable 未坏（与 sums 一致）；root cause 旧 Inno smoke 触碰真实 `dist/stage`/写真实 `dist/out`（475 已改 TEMP 布局+守卫）。**写稿中（20:46）已恢复**：修复 476 从 stage 重建真 Inno → **89,712,234B / `788f5538…`（字节一致）@20:46:12**；`SHA256SUMS` 20:46:16 恢复；0.1.1 夹具清除；`Man大文件 dist-out` 副本恢复（同 hash/size）；**本评审独立 `-Strict` → OK（exit 0）**；`dist/stage` 仍 OK；readiness p13 回 **1/21/2/4/1/2**（DEFECT 2=GL11D-06/REL-06）；修复 476 现含恢复+恢复审计/provenance+CI 请求+临时卫生。**Lead 20:49：本地 pre-audit 标废（invalid），不得作 F-01/F-03 依据；恢复=卫生与证据修复；F-01/F-03 最终以候选 C 一致 CI/dev-latest 集为准；本地恢复非 F-01 单独前置；修复完成由 verify 复审**；**verify 复审已完成（`c6641c86`，P12/P13：p13/p14=EVIDENCE 1/PARTIAL 21/DEFECT 2；恢复后复审 OK）**；`52ec9af5` status：污染已恢复（同 hash、夹具清除、verify 复审 OK）但 pre-audit only/F-01 保持。F-01 保持 `FIXED_AWAITING_REVIEW`/OPEN；**IR-20 → `CLOSED_BY_REVIEW`（P1 证据完整性事件：污染→恢复字节一致→独立 Strict OK→verify 复审 OK→守卫/记录；本地 pre-audit 仍非 F-01/F-03 关闭依据，F-01/F-03 维持未关闭；如再污染/恢复不可复现即重开）**。
- **Linux full：3 连绿 + blocking + 观察期退出 + skip/count 审计**（本评审独立 API 核对）：第 7 跑 `51049235501`/a7ae78bf success；第 8 跑 `51052629058`/f32dc2ca 四 job success；**第 9 跑 `51055034344`/404c0fe9 blocking 首跑全绿**（linux-full 更名 `full workspace v1`、无 continue-on-error；步骤 1–12 全 success；check-run 注解含 `LINUX-FULL AUDIT: passed=1636 failed=0 ignored=6 rows=144 failed_lines=0 skip_lines=0`）；本机门 935s/1749/0/6/146（记录值）；skip 对账 111（工作区）/113（总差额）= DAP107 + 4/6 Windows 条件 + 2 ignored-run 行，**无未解释跳过**；**原始日志 artifact 存在（linux-full-logs 29,860B，digest `76e008c5…`）但匿名下载 401**；**IR-05/IR-15 由 OPEN → `FIXED_AWAITING_REVIEW`（未关闭/RESOLVED）**：待原始日志归档/可读 + 候选 C 绑定 + Lead/独立签核；GAP-25 整体不关闭。
- **候选 C 条件收紧**：C 须 **>a7ae78bf 且含 f32dc2ca、404c0fe9、34ce4f98**（观察期退出/blocking/回填；建议含 B4-R8 M-01 证据提交），并完成 **F-05 release.yml portable+provenance**、**dev-latest 一致集重发**（当前仍在移动：独立 API 见 full/Inno/Linux 已更新至 `7f994150` 轮次、portable 仍 12-12、**无 provenance**；release run 509 18cd? `81cdbc9a` in_progress）、F-03/F-04、证据重生成（M-01 在途）、日志归档、独立复评。
- **F-02**：473（Linux install.sh full 载荷/清单 + F-03 8a7c77e5 预审）、474（Linux install.sh 升级事务化/回滚 + FI smoke）、475（Linux deb 无 root 生命周期 + Inno 卸载器损坏/恢复 + Inno smoke TEMP 布局加固 + stage 事故恢复）已提交；**余项**：rpm 本地、硬断电/kill、磁盘不足/只读回滚、离线、clean VM、Inno 完整 full 复跑；**F-02 未全关**；P0 损失/29 例目录仍 executed=0。
- **F-05 / 476 / B4-R8**：`release.yml` **仍无 portable 上传/provenance 步骤**（本评审读 workflow 确认；dev-latest 无 `release-provenance.json`）；476 仅**请求文档+机制仿真+临时卫生**（未应用；owner 主线/Lead）；**新增 IR-21 [P2]（F-05 未挂接 + dev-latest 多快照/移动中）**；B4-R8 M-01 证据刷新在途（conformance=`34ce4f98`@20:29、real-bench/h3-soak/evidence-counts 已改未提交；EV 计划未重生成）；readiness p12 = 1/19/4/4/1/2（DEFECT=GL10-S4/GL11D-06/REL-02/REL-06，污染所致）；p10 曾 1/21/2/4/1/2。
- **新发现 2 项**：**IR-20 [P1] F-03 本地 pre-audit 污染/失效**；**IR-21 [P2] F-05 未挂接 + dev-latest 多快照/移动中**。**IR-05/IR-15 → `FIXED_AWAITING_REVIEW`**；IR-07/IR-16 保持 `FIXED_AWAITING_REVIEW`；IR-18/IR-19 保持 OPEN（更新）；IR-04/09/10/11/12 PARTIAL；IR-06 OPEN；P0 OPEN；IR-13/14/17 CLOSED（P2）；关闭数仍 3（P0/P1 0 关闭）。

---

## 1. F-03 本地 Windows 候选集污染（IR-20 [P1]；F-01 保持）

### 1.1 本评审独立只读核对（20:37–20:38）
| 检查 | 结果 |
|---|---|
| `dist/out` 文件 | `ManLang-Setup-0.1.0-x64.exe` **2,104,303B** `eb2f7d9b56f456d5…`（20:19:54）；`ManLang-Setup-0.1.1-x64.exe` **2,104,309B** `bf70cc4035358f24…`（20:19:56）；full 149,973,531B（19:30:05）；portable 1,772,132B（19:23:14）；`SHA256SUMS` 327B（19:32:37，仍列真 Inno `788f5538…`） |
| `install-verify-artifacts -ArtifactsDir dist/out -ExpectCommit 0c7224aa -Strict -NoWrite` | **exit 2；FINDINGS(1)：`sums-mismatch` `ManLang-Setup-0.1.0-x64.exe`；note：`ManLang-Setup-0.1.1-x64.exe` 未列入任何 SHA256SUMS** |
| `-PackageDir dist/stage -ExpectCommit 0c7224aa -Strict -NoWrite` | **exit 0 / OK**（448 清单文件 + manifest=449；commit=0c7224aa；LICENSE/SBOM/hash 一致） |
| `Man大文件\构建产物\Man语言开发\dist-out` | 同步被污染（0.1.0/0.1.1 夹具 + 旧 SHA256SUMS + full/portable） |
| >50MB `ManLang-Setup-*.exe` 搜索（Man大文件/dist/%TEMP%） | **无** → 真候选 Inno 本地无备份 |
| 真 Inno | **缺失**（原 85.56MB/`788f5538…`，19:32:34；不在 dist/out/备份） |

### 1.2 事实/根因/影响（verify `verify-f03-local-preaudit-contamination-2026-12-22.md` + 修复 475）
- **时间线**：19:32:34 真 Inno 写入 → 19:32:37 SHA256SUMS → **20:17:02/05 真 Inno 位置被 2.01MB 夹具替换** → 20:17–20:18 readiness p11 采样 DEFECT 4（GL10-S4/REL-02 由 PARTIAL→DEFECT）→ 20:19:54/56 夹具再次写入 → 20:23 仍为夹具。
- **根因**：旧 `inno-upgrade-smoke.ps1` 写真实 `dist/out`/移动真实 `dist/stage`（修复 475 记录：旧脚本移动真实 stage 遇 clang.exe 占用失败→stage 残缺 448 缺 441；旧/本次夹具覆盖真实 Inno）；**475 已改 TEMP 布局**（`$T\layout\{windows,stage,out}`；永不触碰真实 stage/out）+ finally 清理 + 新布局 smoke ALL PASS；但**真 Inno 未恢复、夹具已进入真实 dist/out 与 Man大文件副本**。
- **影响**：本地 F-03 Windows pre-audit **失效**；`REL-02=DEFECT`、`GL10-S4=DEFECT`；p11/p12=**1/19/4/4/1/2**（p10 曾 1/21/2/4/1/2）——**p11 是污染后真实状态，非误报**；**F-01 本地 pre-audit 依据不再成立**（F-01 本已 OPEN）；`dist/stage` 已恢复且 Strict OK；full/portable 未坏；候选 C/D107 本不依赖本地重建；skip 审计/CI 不受影响。
- **修复/恢复条件（交 Lead/修复/verify；不代签）**：
  1. **本地恢复（若继续本地 pre-audit）**：从已恢复 `dist/stage`（448/0；0c7224aa）重建真候选 Inno（期望 85.56MB/`788f5538…`；可复现则同 hash，否则**重新记录 hash/重算 SHA256SUMS/重生成 provenance/重跑安装 smoke**）；清理 0.1.0/0.1.1 夹具（dist/out + Man大文件副本）；补/核守卫（smoke 永不写真实 dist/out/stage；hash/mtime 断言）；**verify 复审**（dist/out Strict findings=0 + provenance + stage；readiness 重跑；p11/p12 保留为污染事件证据）。
  2. **D107 路线（候选 C = CI/dev-latest 一致集）**：**本地恢复不是 F-01/F-03 关闭的严格前置**；但本地 `dist/out` 不得继续被当作候选/证据：**要么恢复并重审，要么明确标废/清理并记录**（含 Man大文件副本；p11/p12/污染文档入证据索引）；F-01 关闭以**新 C 的 CI/dev-latest 一致集**（含 Linux 3 + portable + provenance）审计为准。
  3. **修复 476 WIP**：为 CI 挂接请求（portable+provenance）+ 机制仿真 + 临时卫生（`repair-476-*`、`release-ci-hook-request-2026-12-22.md`）；**不含 Inno 恢复/CI workflow 修改**；owner 主线/Lead；当前未提交/未应用。
- **Lead 20:49 决策（IR-20）**：本地 F-03 pre-audit **标废（invalid）**，不得作 F-01/F-03 关闭依据；修复从 stage 重建真 Inno/清理夹具/守卫是**卫生与证据修复**；**F-01/F-03 最终以候选 C 的一致 CI/dev-latest 集为准**，本地恢复**不是 F-01 单独前置**；修复完成由 **verify 复审**；F-01 保持 OPEN。
- **F-01 仍 `FIXED_AWAITING_REVIEW`/OPEN**（本评审不代签）：本地 pre-audit 不能作关闭依据；最小条件见 §3。

---

## 2. Linux full：3 连绿、观察期退出、skip/count 审计（IR-05/IR-15 → FIXED_AWAITING_REVIEW）

### 2.1 本评审独立 API 核对（匿名 GitHub API；20:38）
| 对象 | 独立核对结果 |
|---|---|
| run `51049235501`（a7ae78bf，第 7 跑/首绿） | ci run **completed/success**；run_number 1263；11:45:50Z–11:57:45Z |
| run `51052629058`（f32dc2ca，第 8 跑/第 2 绿） | ci run success；**4 jobs 全 success**（`test (ubuntu-latest)`、`test (ubuntu-24.04-arm)`、`test (windows-latest)`、`linux-full (ubuntu; observing v1)`）；linux-full 步骤 1–12 全 success（Preflight、--no-run、cargo test、Ignored gate tests、Skip/count audit、Upload）；windows job：Tests/Conformance/Docs contracts/Portable package/Smoke 全 success |
| run `51055034344`（404c0fe9，**第 9 跑/blocking 首跑**） | ci run **completed/success**；4 jobs success；**`linux-full (ubuntu; full workspace v1)` success**，步骤：Preflight、--no-run、cargo test、**Ignored gate tests**、**Skip/count audit (notices; logs need auth)**、Upload 全 success；无 continue-on-error（job 名已更名；ci.yml@404c0fe9 移除） |
| check-run 注解（run 9 linux-full，id 157636556235） | Node warning + **`LINUX-FULL AUDIT: passed=1636 failed=0 ignored=6 rows=144 failed_lines=0 skip_lines=0`**（notice） |
| artifacts（run 9） | **`linux-full-logs` id 17545916516，29,860B，digest `sha256:76e008c5…`，created 12:22:33Z，expires 2027-03-22**；`conformance-report-windows` id 17545792997，1,621B；**artifact zip 匿名下载 401（Requires authentication）** |
| manifest | commit=404c0fe9；round **B4-R8/40**；tests 1749；runs 9（7/8/9 success）；`linux_full_ci.status`=blocking（R7 起）、连续 3 绿、first_green=`51049235501/a7ae78bf`；GAP-25 Linux 子项计为达成、**GAP-25 整体未关闭**；IR-05 主线 RESOLVED 待评审 |
| 门/记录 | 935s（19:46:42–20:02:17；1749/0/6/146；QUALITY GATE PASSED；EVIDENCE OK；docs Step PASS；QEMU smoke + H1 120；记录值，未重跑/原始日志未归档） |

### 2.2 skip/count 审计与 111/113 对账（verify `32309a41`/`verify-linux-full-run8-skip-audit-2026-12-22.md`；本评审 API 核对 notice）
- 8/9 跑 audit notice 一致：`passed=1636 failed=0 ignored=6 rows=144 failed_lines=0 skip_lines=0`；无 `SKIP:` 注解；无 `lld-link not found`/`OVMF firmware not found` 告警；ignored 6 与 Windows 同；Ignored gate tests 步骤单独 success（QEMU 全局地址 + H1 120，不计入 notice）。
- **对账**：Windows 1749+6=1755（146 行 = 144 工作区行 + 2 ignored 复跑行）vs Linux 1636+6=1642（144 行）→ 总差 **113** = DAP 107（`dap.rs` `#![cfg(windows)]`）+ 6 项 Windows 条件测试（`checks.rs` 4 + 2 平台条件）；**工作区 pass 差 111 = 107 + 4**（checks 4），余 2 = ignored 复跑行（Linux 在单独步骤）；**两种拆法一致、无未解释跳过/失败/计数差额**。
- **限制（如实）**：审计基于 **audit notice/check-run 注解/步骤结论/源码/公开 API 快照**，非日志逐行；ignored 6 名单、`host_debug…` early-return 跳过行、`tier2_*` 输出未从原始日志逐行核对；**原始日志 artifact 需认证（401），本评审/verify 均未读取**。

### 2.3 IR-05 / IR-15 判定（本评审）
- **IR-15（Linux full 诊断/CI 可观测性缺陷）**：根因已确认并修复（`35110f54`：GHA `shell: bash` 默认 `-e`；`set +e` + `--no-run` + 注解；`8a7c77e5`/`a7ae78bf` 修测试；`f32dc2ca` 加 Skip/count audit notice）；第 8/9 跑注解与 audit notice 由本评审独立 API 核对生效；**诊断缺陷已解决**。
- **IR-05（Linux 宿主原生全量未跑）**：3 连绿（7/8/9）+ blocking + 观察期退出 + skip/count 审计 + 本机门记录 + GAP-25 Linux 子项口径已具备；**但**：① 原始日志/artifact **未归档且匿名不可读**（401；artifact 存在 29,860B/digest）；② 审计为 notice+API+源码级（非日志逐行）；③ **候选 C 未冻结/未绑定**（C 须含 404c0fe9/34ce4f98）；④ GAP-25 整体（parse/verify1/moves/night soak/multi-machine 等）与 Linux ELF `-g`/fmt/clippy/H2/H3/真机/clean VM 未完成；⑤ 无 gh token（本评审为匿名 API + 本地记录）。
- **判定**：**IR-05 与 IR-15 均由 OPEN → `FIXED_AWAITING_REVIEW`（未 CLOSED/RESOLVED）**。**Lead 20:49 决策**：维持 `FIXED_AWAITING_REVIEW`、**不写 CLOSED**；Lead 接受 **run 3 绿/blocking + check-run audit notice + skip 对账 + 源码级审计 + 匿名 API 核对**作为技术证据；**artifact `linux-full-logs` 匿名 401/无 token 的限制如实记录**；最终关闭待 **候选 C 绑定 + 原始日志归档（有 token 时）/限制接受 + 独立签核**；**GAP-25 整体不关**。**最小关闭证据（更新）**：① Lead/主线归档 `linux-full-logs`（run 9 id 17545916516 29,860B `76e008c5…`；+ run 8/7）或提供 token/登录导出供独立逐行核对（ignored 6 名单、`host_debug` 跳过、UEFI 输出），或 Lead/用户书面接受 notice/API/源码级审计+401 限制；② 候选 C 冻结且 >a7ae78bf 含 f32dc2ca+404c0fe9/34ce4f98（建议含 B4-R8）；③ Lead/独立评审对观察期退出/GAP-25 Linux 子项口径签核，并记录 L2 限制与 GAP-25 整体未关；④ 原始门日志归档（935s 等）与 CI run 记录绑定 C。**本评审不提前关闭、不写“Linux 全量通过”/不关 GAP-25 整体**。

---

## 3. F-01 最小关闭条件（P5 更新；不代签；D107）

1. **C 固定**：Lead 选定候选 C（须 >a7ae78bf 且含 f32dc2ca、404c0fe9、34ce4f98；建议含 B4-R8/M-01 证据提交）；冻结后不再改代码/证据。
2. **D107 一致集 + F-05**：`release.yml` 应用 476 请求（portable 构建/上传 + provenance 生成/上传 + 排除自引用）；同 C release run 产出 **9 项资产**（full/portable 新/Inno/tar/deb/rpm/SHA256SUMS 含 portable/SHA256SUMS-linux/provenance）；dev-latest 稳定、不再移动；**当前不合格**（portable 仍 12-12、无 provenance；full/Inno/Linux 已更新至 `7f994150` 轮次；release 509 `81cdbc9a` in_progress）。
3. **独立审计**：下载同 C 资产 → `install-verify-artifacts -Strict` findings=0；`provenance.ps1 -Strict`（commit=C/run id/sums_ok/audit findings 0/is_release=false/is_signed=false）；portable zip manifest=C/LICENSE=MITNC/SBOM=LicenseRef-MITNC-1.0；**Linux 内部 SBOM/许可**当前审计器不解包（476 §2 如实；CI job 有 manifest commit 断言）→ 建议 F-06 增强或 CI 日志核对。
4. **本地 pre-audit（IR-20；Lead 20:49 已定）**：**标废（invalid），不得作 F-01/F-03 依据**；修复从 stage 重建真 Inno/清理夹具/守卫=**卫生与证据修复**；**本地恢复不是 F-01 单独前置**，F-01/F-03 最终以 **候选 C 一致 CI/dev-latest 集**为准；恢复/清理完成后由 **verify 复审**；p11/p12/污染文档入证据索引；若继续本地 pre-audit，必须先恢复真 Inno/重记 hash/sums/provenance/smoke + verify 复审。
5. **F-04**：非 F-01 元数据单独必要条件；D107 下用一致集实跑（VM 标 VM；真机/物理 ENV_BLOCKED）；F-04 未做阻碍 F-03 全关/候选 C。
6. **独立复评 + Lead/用户签核**：本评审不代签；F-01 当前 `FIXED_AWAITING_REVIEW`/OPEN。

---

## 4. 候选 C 条件更新（P5）

- **C 下界**：**> a7ae78bf 且含 `f32dc2ca` + `404c0fe9` + `34ce4f98`**（观察期退出/更名/blocking/回填；建议含 B4-R8 M-01 提交与 R7 之后修复）；`8a7c77e5`/`a7ae78bf` 快照均过时；本地 `0c7224aa` 集已污染（IR-20）。
- **F-05/一致集**：release.yml 挂 portable+provenance（头号卡点）；dev-latest 重发为同 C 9 项一致集；消除多快照/移动中（当前：本地 0c7224aa 污染、dev-latest 全/Inno/Linux=`7f994150`、portable 12-12、8a7c77e5 Linux 预审）；F-05 未挂接前候选 C 不可冻结。
- **F-03/F-01/F-04**：F-03 全量（Windows+Linux+portable+provenance）按 C 重建/审计；F-01 按 §3；F-04 用一致集（clean VM/Fedora/离线/回滚；真机 ENV_BLOCKED）；F-02 余项（rpm/硬断电/磁盘不足/离线/clean VM）。
- **Linux**：C 上需保持 3 连绿/blocking（或在 C 上重跑绿）；原始 `linux-full-logs` 归档可读；skip/count 审计记录绑定 C；R-06 CI 实跑（run 9 windows job Docs contracts step success 已由 API 核对）。
- **证据重生成**：B4-R8 M-01 在途（conformance=34ce4f98@20:29、real-bench/h3-soak/evidence-counts 已改未提交；EV 计划未重生成；readiness p12 污染态）→ 全清绑定 C、EV stale/missing/drift 清零、原始门日志归档。
- **IR 闭环**：IR-20/21 关闭；IR-05/15/07/16 关闭证据；IR-18/19 关闭；IR-04/09/10/11/12；L2/L3；R-09/GAP-31；候选 C 冻结+证据包+复评；P0 不 waiver；GAP-25 整体不关闭；1.0 NPU GAP-32a 模拟基线（不属 Gate-L）、GAP-32b 用户无卡延后；真机/物理 ENV_BLOCKED。

---

## 5. F-02 473/474/475（只读审阅；未重跑 WSL/deb/Inno）

| 修复 | 内容（提交信息/repair 文档） | 本评审核对/边界 |
|---|---|---|
| **473** | F-03 Linux 预审（Lead 集=run 503/8a7c77e5）+ `install.sh` 缺 `lib/`/`mans.lock`/`man-env.sh` 修复（D53/D16）+ WSL 实装（commit 8a7c77e5+LLVM 23.1.7、doctor 0/0、卸载仅用户文件） | 预审在 **8a7c77e5**（非 C）；仅 pre-audit；Linux 内部 SBOM 未本地审计；WSL≠clean OS |
| **474** | `install.sh` 升级事务化（manifest 形状校验拒绝；--force 备份→失败回滚；EXIT trap；新 upgrade smoke；旧脚本 FAILED 负对照）；真实 run-503 tar WSL 验证 | 本机/WSL 夹具+真实 run-503 tar；余项 deb/rpm/硬断电/kill/磁盘不足/离线/clean VM；未独立重跑 |
| **475** | deb 无 root 生命周期（WSL fake root：装 0.1.0→升 0.1.1→降/回滚→dpkg -r 零残留）；Inno 卸载器损坏/恢复（真实候选安装器探针）；**Inno smoke TEMP 布局加固 + stage 事故恢复** | rpm 本地环境阻塞（无 rpm/sudo）；**事故恢复 stage 448/0（本评审独立 Strict OK）但真 Inno/dist/out 未恢复（IR-20）**；Inno 完整 `-Full` 未重跑；clean VM 未跑 |
- **F-02 仍未全关**：rpm 本地/硬断电/kill/磁盘不足/只读回滚/离线/clean VM/Inno 完整 full；P0 损失 4 类与 **29 例 FI 目录仍 executed=0**；IR-03 OPEN；F-02 余项与 IR-20 恢复分开记。
- **476 WIP**：`repair-476-ci-hook-proposal-temp` + `release-ci-hook-request`（F-05/F-03 CI 请求；3 处可粘贴 YAML；机制仿真混合 C 只验串联；**未改 workflow**）+ 临时卫生（>30min 14 项）；**未提交/未应用**；owner 主线/Lead。

---

## 6. F-05 / dev-latest / B4-R8（IR-21 [P2]）

- **release.yml 仍未挂接**（本评审读 workflow：无 portable 上传行、无 provenance 步骤；仅注释/既有 full/Inno/Linux 逻辑）→ **F-05 未做**；476 仅请求+仿真。
- **dev-latest（本评审独立 API，20:38；release updated_at=2026-12-22T12:31:54Z=20:31:54+08）**：assets 8 项——
  - Linux：rpm 129,309,992B `sha256:ce7d35cb…`；tar 174,031,774B `85874c41…`；deb 172,845,374B `049f31ea…`（12:26:55–12:27:27Z）；
  - Windows full 153,457,033B `sha256:c7655749…`、Inno 89,786,325B `sha256:69335270…`（12:31:44Z）；
  - `SHA256SUMS` 514B `7c683355…`（12:31:54Z）、`SHA256SUMS-linux` 291B `fdc487bd…`（12:27:29Z）；
  - **portable 仍 12-12 834,480B `baee3aba…`（12-12T12:08:36Z）**；**无 `release-provenance.json`**。
  - → **仍非一致集**；full/Inno/Linux 来自 **release run 508（head `7f994150`）success（12:31:59Z 更新）**；**release run 509（head `81cdbc9a`，id 51056460711）in_progress**（12:32:06Z 更新）→ **dev-latest 仍在移动/多快照**；Lead 20:0x“dev-latest=a7ae78bf”已被 508 覆盖（本评审 API 独立核对）。
- **B4-R8 M-01 已提交 `9f5383d7`（20:4x）**：conformance 15/0（正 108/负 118/总 226；target 15；H2 差分 8/12/6/4；grammar 69/17/11/5/95；probes 8/0；wall 243.3s）+ real-bench debug/release（checksum=true；median 0.915/0.916）+ H3 soak 5×/3× + elf-repro equal+smoke ok（`de2842ba…`/4,334,976）+ evidence-counts（1753/6/1747/1749）+ H2 单批 30 例；**manifest↔报告 drift 消除**；候选 C 未冻结 → IR-04 待 C；**EV 计划仍 p7（未重生成；EV 仍 11/1/2/8）**；readiness p13（20:49:54，head 9f5383d7 dirty 23）= **1/21/2/4/1/2**（DEFECT=GL11D-06/REL-06；p12 污染态 1/19/4/4/1/2；p10 1/21/2/4/1/2）；manifest commit=34ce4f98、round=B4-R9/40（20:46:31）；M-01 证据绑定 **34ce4f98**（非 C；候选 C 须含 9f5383d7 或按 C 重生成）。
- **IR-21 [P2]**：F-05 未挂接 + dev-latest 多快照/移动中（508→509；portable 旧；无 provenance；候选 C 无法绑定稳定集）；关闭 = release.yml 挂接 + 同 C 9 项一致集重发 + dev-latest 稳定 + 独立审计（Strict/provenance/portable）+ 候选 C 绑定。

---

## 7. IR 状态变化（P5）

| IR | 严重度 | P4 后 | P5 | 依据 |
|---|---|---|---|---|
| IR-01/02/03 | P0 | OPEN | **OPEN** | P0 三 GAP 未关；29/29 executed=0；F-02 局部；无 P0 关闭；不 waiver |
| IR-04 | P1 | PARTIAL | **PARTIAL**（M-01 已提交 9f5383d7；EV 未重生成） | M-01 committed：conformance 15/0/226、realbench checksum、H3、elf、counts 1753/6/1747/1749、drift 消除；EV 仍 p7（11/1/2/8，未重生成）；证据绑 34ce4f98（非 C）；原日志未归档；p13 1/21/2/4/1/2 |
| IR-05 | P1 | FIXED?→OPEN | **FIXED_AWAITING_REVIEW** | 3 连绿+blocking+观察期退出+skip 审计（API 独立核对）；待原始日志归档（401）、C 绑定、Lead/独立签核；GAP-25 整体不关 |
| IR-06 | P1 | OPEN | **OPEN** | readiness ENV 4；VM/GHA；F-04 待；真机/物理 ENV_BLOCKED |
| IR-07 | P1 | FIXED_AWAITING_REVIEW | **FIXED_AWAITING_REVIEW**（F-01 保持 OPEN） | 本地 pre-audit 失效（IR-20）；D107 走 C 一致集；最小条件 §3；不代签 |
| IR-08 | P1 | OPEN | **OPEN**（F-03 本地 pre-audit 失效；stage OK） | 真 Inno 缺失/夹具/SHA 旧；Linux 8a7c77e5 预审仅 pre-audit；dev-latest 非一致；F-04/F-05/F-02 余项；IR-20/21 |
| IR-09 | P1 | PARTIAL | **PARTIAL** | P5 targeted；L2；无候选 C 复评/L3；R-09/GAP-31 未签 |
| IR-10 | P2 | PARTIAL | **PARTIAL**（CI 7/8/9 已独立 API 核；日志/归档待） | run 7/8/9 success + jobs/annotations/artifacts 列表 API 核对；artifact zip 401；原始日志未归档；release/dev-latest API 核；R-06/F-05 |
| IR-11 | P2 | PARTIAL | **PARTIAL**（R-06 CI 实跑已核） | run 9 windows job：Tests/Conformance/Docs contracts/Portable/Smoke 全 success（API 核）→ R-06 docs step CI 实跑通过；R-03/BI 单一源/contract-all 重跑仍待 |
| IR-12 | P2 | PARTIAL | **PARTIAL** | manifest 更新（404c0fe9/B4-R8/runs 9/blocking/first_green）；仍：gate_l 2530 旧、open_p1=22、22 GAP-07 旧（无 R13）、GAP-31 ⬜、历史标签；HANDOFF 44 行/1 H1；17/RN 已清部分 |
| IR-13 | P2 | CLOSED | **CLOSED** | HTML 307,605/`c32f8156…` 未变（18:59:01）；P8 未改；GL-05/06 未完成 |
| IR-14 | P2 | CLOSED | **CLOSED** | HANDOFF 44 行/6,902 字符/1 H1（单份）；再追加旧副本即重开 |
| IR-15 | P1 | OPEN | **FIXED_AWAITING_REVIEW** | 根因修；注解/audit notice API 独立核对生效；3 连绿+skip 审计；待原始日志归档、C 绑定、Lead/独立签核 |
| IR-16 | P2 | FIXED_AWAITING_REVIEW | **FIXED_AWAITING_REVIEW** | 残余：probe JSON ANSI/空 net、readiness ENV 分级、17 L277、RN L69（未清） |
| IR-17 | P2 | CLOSED | **CLOSED** | GAP-33（含 F10）；F9 修；路由更新；非 Gate-L |
| IR-18 | P2 | OPEN | **OPEN** | 本地 pre-audit 污染失效；Linux 预审 8a7c77e5 仅 pre-audit；dev-latest 非一致/移动（7f994150/509）；F-05/F-04；IR-20/21 |
| IR-19 | P2 | OPEN | **OPEN** | C 须 >a7ae78bf 含 f32dc2ca+404c0fe9/34ce4f98（建议 B4-R8）；dev-latest 多快照；IR-20/21；最终 C 重建/重审 |
| **IR-20** | **P1（新）** | — | **CLOSED_BY_REVIEW**（P1 证据完整性事件；本地 pre-audit 仍非 F-01/F-03 依据） | 写稿中 20:46 恢复：真 Inno 89,712,234B/`788f5538…`（字节一致）、SHA256SUMS 恢复、0.1.1 清除、Man大文件副本恢复；本评审独立 Strict OK；stage OK；**verify 复审 OK（`c6641c86`；p13/p14=1/21/2/4/1/2）**；`52ec9af5` status 确认；476 含恢复+审计/provenance+CI 请求+临时卫生；475 TEMP 布局/守卫；p11/p12 作污染记录；**Lead 20:49：本地 pre-audit 标废 invalid、不作 F-01/F-03 依据；F-01/F-03 以 C 一致集为准**；再污染/恢复不可复现即重开 |
| **IR-21** | **P2（新）** | — | **OPEN** | F-05 未挂接 + dev-latest 多快照/移动中（508/7f994150→509/81cdbc9a；portable 旧；无 provenance） |

- **计数**：`CLOSED_BY_REVIEW` **4**（IR-13/14/17 P2 + **IR-20 P1**）；**P0 0 项关闭；P1 1 项关闭（IR-20 证据完整性事件；非 Gate-L/P0/产品缺陷）**；`FIXED_AWAITING_REVIEW` 4（IR-05/07/15/16）；未关闭项：IR-01..04、06、08..12、18、19、21（及 IR-05/07/15/16 未关闭）；**新发现 IR-20 [P1]（已关闭）、IR-21 [P2]（OPEN）**；结论不变。

---

## 10. 写稿中更新（20:46–20:55；已独立核）

- **F-03 本地恢复（IR-20）**：修复 476 从 `dist/stage`（448/0）重建真 Inno → `ManLang-Setup-0.1.0-x64.exe` **89,712,234B / `788f5538…`（与污染前字节一致）@20:46:12**；`SHA256SUMS` 20:46:16（3 行：Inno `788f5538…`/portable `a377b477…`/full `c0c73c49…`）；0.1.1 夹具已清除；`Man大文件 dist-out` 副本恢复（Inno 89,712,234B + sums + full/portable）；修复 476 追加 `repair-476-f03-candidate-audit-restored-2026-12-22.json`（20:46:17，head f4b61818，findings 0）/`...provenance-restored...`；**本评审独立 `install-verify-artifacts -ArtifactsDir dist/out -ExpectCommit 0c7224aa -Strict -NoWrite` → OK/exit 0**；`dist/stage` 仍 OK；readiness **p13=1/21/2/4/1/2**（DEFECT 2=GL11D-06/REL-06；GL10-S4/REL-02 回 PARTIAL；REL-01 EVIDENCE）；p11/p12 保留为污染记录。**Lead 20:49**：本地 pre-audit 标废（invalid）、不作 F-01/F-03 依据；恢复=卫生与证据修复；F-01/F-03 以候选 C 一致集为准；verify 复审签核待（p13 已见恢复后计数）。**IR-20 → `FIXED_AWAITING_REVIEW`**。
- **M-01 已提交 `9f5383d7`**（B4-R8/40）：conformance 15/0（正 108/负 118/总 226；target 15；H2 差分 8/12/6/4；grammar 69/17/11/5/95；probes 8/0；wall 243.3s）；real-bench debug/release checksum（median 0.915/0.916）；H3 soak 5×/3×；elf-repro equal+smoke ok；evidence-counts 1753/6/1747/1749；H2 30 例；**manifest↔报告 drift 消除**；证据绑定 `34ce4f98`；**候选 C 未冻结 → IR-04 待 C**；EV 计划仍 p7（未重生成 → 11/1/2/8）；manifest commit=34ce4f98、round=B4-R9/40（20:46:31）。
- **候选 C 更新**：C 须 **>a7ae78bf 且含 f32dc2ca + 404c0fe9/34ce4f98 + 9f5383d7（M-01）**（+ F-05 hook 提交）；本地 pre-audit 已恢复但按 Lead 标废/不作 F-01/F-03 关闭依据；F-01/F-03 以 C 一致 CI/dev-latest 集为准；dev-latest 仍非一致（7f994150 轮次/portable 12-12/无 provenance；509 在跑）；IR-21 保持 OPEN；F-01 保持 `FIXED_AWAITING_REVIEW`/OPEN；不宣告候选 C/Gate-L。

---

## 8. 需 Lead/用户决策（P5）

1. **IR-05/IR-15 关闭（Lead 20:49 已定）**：维持 `FIXED_AWAITING_REVIEW`、不写 CLOSED；Lead 接受 3 绿/blocking + check-run audit notice + skip 对账 + 源码级审计 + 匿名 API 核对为技术证据；artifact 401/无 token 限制记录；**最终关闭待：候选 C 绑定 + 原始日志归档（有 token 时）/限制接受 + 独立签核**；GAP-25 整体不关。待办：归档 `linux-full-logs`（run 9 id 17545916516/29,860B/`76e008c5…`；run 8/7）或 token；C 上签核 GAP-25 Linux 子项。
2. **IR-20 本地 pre-audit（Lead 20:49 已定）**：本地 F-03 pre-audit **标废 invalid**；修复从 stage 重建真 Inno/清理夹具/守卫=卫生与证据修复；F-01/F-03 最终以 C 一致 CI/dev-latest 集为准，本地恢复非 F-01 单独前置；修复完成由 verify 复审；p11/p12 作污染记录；F-01 保持 OPEN。
3. **F-05/CI 挂接（IR-21；头号卡点）**：release.yml 应用 476 请求（portable+provenance）；同 C 重发一致集；dev-latest 稳定（当前 7f994150/509 移动中）；候选 C 冻结时点（>a7ae78bf 含 f32dc2ca+404c0fe9/34ce4f98，建议 B4-R8 M-01）。
4. **B4-R8 M-01**：evidence 已改未提交/EV 未重生成；提交后重跑 EV/readiness；候选 C 是否含 B4-R8。
5. **F-02 余项/F-04**：rpm 本地、硬断电/kill、磁盘不足、离线、clean VM、Inno 完整 full；F-04 环境（cloud image/ISO/GHA）；P0 损失/29 例目录仍 executed=0（IR-03 不关）。
6. **IR-12/16 残余**：manifest gate_l/open_p1、22 GAP-07/GAP-31、17 L277、RN L69、probe parser、readiness ENV 分级、历史标签。
7. **L2/L3、R-09/GAP-31、候选 C 冻结/证据包/复评**；NPU GAP-32a（1.0 后续）/GAP-32b 延后；P0 不 waiver。

---

## 9. 在途/未覆盖/诚实声明

- **在途（未提交/未审）**：B4-R8 M-01（conformance/realbench/h3-soak/evidence-counts 修改；EV 未重生成）；修复 476（CI 请求/仿真/临时卫生；untracked）；verify 污染/阶段/p12 文档（untracked）；dev-latest release 509（81cdbc9a in_progress）；本地 dist/out 污染未恢复；锁 20:25 起被占用（写稿时 20:38 仍锁，owner 未知；本评审不抢锁）。
- **未覆盖**：cargo/check/全量门/QEMU/VM/构建/安装器/WSL；原始 GHA job 日志/artifact 内容（401）；本地安装/卸载实跑；Linux 资产重新下载/解包；rpm 本地；F-04 clean VM；候选 C 全量复评；L3；真机/物理；NPU 实现。
- **不作为证据**：本机安装实跑（≠clean VM）；夹具/污染集；pre-audit（≠候选）；notice/API 级 skip 审计（≠日志逐行）；QEMU/VM（≠真机）；dev-latest 任一中间快照；未提交 M-01/476/verify 文档。
- **结论**：**Gate-L NOT PASSED；1.0 NOT COMPLETE；NOT READY TO RELEASE；P0 不得 waiver；L2 保持；候选 C 未冻结/未就绪；未宣告候选 C/Gate-L/发布。**
