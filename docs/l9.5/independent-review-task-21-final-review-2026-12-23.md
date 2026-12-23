# 独立评审 P7 / task-21：候选 C/C+1 最终收口复核（C=b1d569b8；C+1=E `6881e9a3`/源 F `1f0e715c`；2026-12-23 11:2x–12:0x）

> 角色：独立评审 AI `independent-review`（**L2 只读**；不跑 cargo/check/QEMU/VM/构建/安装器；不改被审对象；只写 `docs/l9.5/independent-review-*`）。
> 触发：Lead 11:23「启动 task-21」（用户 11:23 恢复）。独立手段：git 祖先/diff/tree hash 只读；匿名 GitHub API（release `51212950776`、CI `51203987608`、dev-latest）；归档 `Man大文件\candidate-c1-6881e9a3`（9 项 + `ARCHIVE-SHA256.json` + provenance）只读核对；verify `f6637c1d` 审计/readiness c1/EV p13；F-04 clean VM 报告；tree-equiv attestation 逐项复核。
> 结论：**Gate-L NOT PASSED；1.0 NOT COMPLETE；NOT READY TO RELEASE；P0 不 waiver；L2 保持；无发布。** C+1（E=`6881e9a3`/源 F=`1f0e715c`/base C=`b1d569b8`）呈现为**候选收口就绪**（9 项一致 + SBOM/许可齐全 + 审计/CI/release 通过），**但 F-04、F-03、F-02、H3-overnight、P0/GAP-25/GL-11 仍未完成**；不宣告候选 C+1 通过/Gate-L/1.0/发布。
> **本轮建议**：**F-01 建议关闭（IR-07 → `CLOSED_BY_REVIEW`，待 Lead/用户签核）**；**IR-23 关闭**（C+1 不含 B5）；**IR-22 → `FIXED_AWAITING_REVIEW`**（Linux SBOM 缺口在 C+1 解决；余 Inno 内部/自洽/rpm WSL 限制）；**F-03/F-04/IR-06 保持 OPEN**；**IR-24 [P2] H3-overnight、IR-25 [P2] verify 文档 provenance 大小笔误** 新增；**IR-04/IR-08/IR-16 → `FIXED_AWAITING_REVIEW`**；**IR-12 PARTIAL**；**P0 IR-01/02/03 OPEN**，**29/29 FI executed=0**。

---

## 1. C+1 身份、基线与范围（独立核对）

| 项 | 结果 |
|---|---|
| 候选 C（前一） | **`b1d569b8`** 固定；归档 `Man大文件\candidate-C-b1d569b8` 未改；C 的 9 项/release `51068716346`/CI `51068716438` 原样保留；C 的 Linux tar/deb/rpm **无 SBOM** 限制保留、不回填 |
| **C+1 标识 E** | **`6881e9a3`**（`docs(candidate-c1): 证据/清单对齐`；2026-12-23 08:02:52）；release/资产/CI 用 E |
| **C+1 源 F** | **`1f0e715c`**（`fix(dist): 修复 481——Linux tar/deb/rpm 补 SBOM/许可一致性`；07:47:20；**parent=C**；`git log C..F` 仅 F 1 个提交） |
| 拓扑（独立 git） | `F = C + dist/linux 10 文件`（audit-packages.py/install-smoke/install-snapshot/install-upgrade-smoke/make-deb/make-rpm/make-sbom/package-full/package_meta/sbom-smoke）；`E = F + 3 文件`（`docs/l9.5/candidate-c1-gate-2026-12-23.md`、`docs/l9.5/evidence-counts.json`、`status/manifest.json`）；**crates/Cargo.toml/Cargo.lock 在 C/F/E 三处 tree hash 完全相同**；**无 crates/CI/check.ps1/B5**；C→F `non_dist_linux=[]`；C→E count=13、`crates_cargo_ci_checkps1=[]`（独立对照 verify `verify-candidate-c1-integrity-2026-12-23.json`） |
| **B5 不入 C+1** | `C..F` 仅 F；`F..E` 仅 3 文件；**无 B5-R1–R20/B5-R21/R22 提交**（B5-R22 `cb484e32` 等在 main，非 C+1 祖先）→ **IR-23 成立** |
| 工作树 HEAD | `a4c12ae1`（docs C+1 收尾）；C+1 在 **`candidate-c1` 分支**（E/F 非 main 祖先；C+1 候选/发布在分支，main 继续 B5）；C 归档不动；**dev-latest 已被 post-C+1 release 覆盖**（独立 API：updated 2026-12-23T01:30:27Z；资产 full `d1642553…`/portable `2b3dd042…`/Inno `73d4a526…`/tar `0991719c…`/deb `eb3f3aef…`/rpm `fd8c5b13…`/provenance `aa299b18…`/sums `e51256a8…` 等 ≠ C+1）→ **C+1 证据以归档/审计/provenance 为准，不以 dev-latest 为准**（与 Lead 保全口径一致） |

**C+1 计数（实测于 C+1 源树 F）**：本地门 2026-12-23 07:47:39–08:01:21（~822s）**QUALITY GATE PASSED/exit 0；1749 passed / 0 failed / 6 ignored**（tests 1753/ignored 6/cargo-passed 1747/gate_expected 1749/reruns 2；bins 129；QEMU boot smoke PASS；**未单列 QEMU 8/8，不宣称**）；`manifest@E` commit=**F**、tests=1749、candidate_c=C+1；`counts@E` commit=**F**、totals 1753/6/1747/1749/2；**不抄 C 1749 或 B5 1751/1756/1749/1750**（独立核对）。

---

## 2. C+1 release / CI / 9 项审计（独立核对）

- **release run `51212950776`**（API 独立核）：workflow_dispatch；branch `candidate-c1`；head **E=6881e9a3**；**completed/success**（run_number 534；00:54:15Z–01:17:24Z）；jobs：`linux-full (ubuntu)` success、`windows-full (windows)` success；**9 项归档 `Man大文件\candidate-c1-6881e9a3`**（+`ARCHIVE-SHA256.json`/README/日志）。
- **CI run `51203987608`**（API 独立核）：push candidate-c1、head E；**completed/success**（00:03:10Z–00:16:28Z；run_number 1347）；四 job（linux-full/ubuntu/arm/windows）全 success；verify 记录 linux-full check-run notice=`LINUX-FULL AUDIT: passed=1636 failed=0 ignored=6 rows=144 failed_lines=0 skip_lines=0`；windows `doctor: 0 errors, 0 warnings`；**C+1 CI 用 candidate-c1 分支 ci.yml（无 B5 CI 改动）**。
- **9 项（archive；独立核对 ARCHIVE-SHA256/大小/hash 与 verify 一致）**：deb 172,850,064/`69a60e1f…`；rpm 129,311,768/`c72a9f2d…`；tar 174,038,103/`05971f24…`；full 153,457,026/`cc9a3e62…`；portable 1,839,479/`aebc2a56…`；Inno 89,779,007/`37c8137e…`；`SHA256SUMS` 514/`a04457ee…`；`SHA256SUMS-linux` 291/`0a276475…`；`release-provenance.json` **6,213B/`50182398…`**。
- **provenance（本评审读归档）**：`commit=E`、`ci.run_id=51212950776`、run_url 正确、`is_signed=false`、`is_release=false`、`assets=8`、audit findings=0/verdict OK、sums_ok=true（verify/JSON）；**源 F/标识 E**：仓库 `manifest/counts` commit=**F**，资产/包内 manifest/lanc/SBOM/provenance commit=**E**。
- **审计（verify `f6637c1d`）**：Strict `-Strict -AuditLinuxInternals -ExpectCommit 6881e9a3` → **OK/findings 0**（两 sums 全匹配；unlisted 仅 provenance，非 finding）；`audit-packages.py` → **OK/findings 0**；**WSL rpm 6.0.1 载荷审计 23 PASS/0 FAIL**；Windows zip 内部 SBOM：full 449 entries/448 files/SBOM 447 files；portable 7 entries/SBOM 5 files（只读）。
- **Linux SBOM/许可（C+1 修复 481；本评审核对 verify 证据）**：
  - **tar.gz**：根 `sbom.spdx.json` 9,762B/`ab5c8b99…`（SPDX-2.3、CC0-1.0、name `man-lang-0.1.0-linux-x86_64-portable`、creator `Tool: dist/linux/make-sbom.py`、`LicenseRef-MITNC-1.0`、comment host/commit=E/llvm 23.1.7、n_files=14、n_relationships=15）；`LICENSE` 5,165B/`9d9ca130…`；manifest commit=E、LLVM 23.1.7；n_declared=15/n_payload=15。
  - **deb**：`/usr/lib/man-lang/sbom.spdx.json` + `/usr/share/man-lang/sbom.spdx.json` 两路径一致；LICENSE 同；payload_files=21。
  - **rpm**：`rpm -qpl` 30 路径（C 28 + 2 SBOM）；`%{LICENSE}=LicenseRef-MITNC-1.0`；payload `--version`=commit E + LLVM 23.1.7；`doctor` 0/0；SBOM 两路径一致、14 文件逐一 hash/bytes 14/14；`rpm --root -q`/`-e` rc=0 零残留；对照 **C rpm 28 路径/无 SBOM** → 修复 481 生效。
  - **Windows**：full manifest commit=E、448 files、LICENSE MITNC（含 NO CLAUDE）、SBOM `LicenseRef-MITNC-1.0`；portable manifest=E、6 files、SBOM 5 files、无 LLVM（slim）；**Inno 内部未本地读**（CI acceptance+digest 间接）。
  - **C 历史**：C tar/deb/rpm 无 SBOM（仅 LICENSE=MITNC）保持；C 归档/证据原样保留，不回填 C+1。
- **发现（IR-25 [P2]）**：`verify-f03-candidate-c1-full-audit-2026-12-23.md` §2 表把 provenance 写成 **6,205B**（C 的值）；实际 C+1 归档/JSON/integrity 为 **6,213B/`50182398…`**（JSON 第 86–87 行正确）；属**文档笔误**（非资产/审计错误）；建议修正 verify md（不改 C/C+1）。**非阻断**。

---

## 3. F-01 关闭意见（建议关闭；IR-07 → `CLOSED_BY_REVIEW`，待 Lead/用户签核）

**F-01 条件核对（C+1 真实包）**：
- **Windows full/portable**：SBOM=`LicenseRef-MITNC-1.0`、LICENSE=MITNC-1.0（含 NO CLAUDE）、SPDX-2.3、manifest commit=E；✔
- **Linux tar/deb/rpm**：均含 `sbom.spdx.json`（SPDX-2.3/LicenseRef-MITNC-1.0/14 文件逐一 hash 匹配）+ `LICENSE` MITNC；rpm `%{LICENSE}=LicenseRef-MITNC-1.0`；✔（修复 481；C 的历史缺口在 C+1 关闭）
- **发布说明（F-07）**：`docs/l7/release-notes-1.0.md` 已 MITNC/SBOM/不签名/Gate-L 未过/无发布（独立读取）；✔
- **C 历史**：C 冻结版 Linux 无 SBOM 保留（不回填）；C 已被 C+1 取代为候选；C 归档保留。**限制**：Inno 内部未读；审计 self-consistency（非构建来源/非 clean VM）；C+1 未发布/未冻结发布。

**意见**：**F-01 元数据/SBOM/许可条件在 C+1 上已满足**；建议 **关闭 F-01（IR-07 → `CLOSED_BY_REVIEW`）**，由 Lead/用户签核确认；如实记录 C 历史无 SBOM（不回填）、Inno 内部未读、self-consistency。**F-04 不是 F-01 元数据必要条件**（Lead 11:23：F-01 关闭建议由 task-21+Lead/用户；F-04 证据后续补），**F-03/F-04/F-02/H3 保持 OPEN**。若 Lead/用户要求 Inno 内部/clean-VM 后才关 F-01，则保持 `FIXED_AWAITING_REVIEW`；本评审不代签。

---

## 4. F-03 / F-04（保持 OPEN；IR-08/IR-06）

- **F-03**：C+1 候选集审计就绪（Windows 4 + Linux 3 SBOM/许可 + rpm WSL + Strict/audit-packages 0）；**未全关**：F-04（C+1 clean VM/Fedora/Windows 交互/arm64/物理）、IR-22 余限（Inno 内部/自洽/rpm WSL 非 clean）、F-02 余项、H3-overnight、EV tree-equiv/最终签核。**IR-08 → `FIXED_AWAITING_REVIEW`**（不写"F-03 全关"）。
- **F-04（IR-06 OPEN）**：**C clean Linux VM（Ubuntu 24.04 cloud image 607,831,552B sha `8b30889c…`=TUNA；QEMU TCG、离线 `-nic none`、VM 标 VM；C 资产）**：**41 PASS / 12 FAIL**；**逐项归因：产品/资产缺陷 0；环境 1（QEMU CPU：TCG bundled `ld.lld` segfault；WHPX guest 缺 avx/fma→bundled `llvm-as` SIGILL）；工具 11（Ubuntu 24.04 rpm 4.18 `rpm2cpio` >4GB 限制 → cpio 空 → 后续级联失败）**；PASS：tar 安装/doctor/new、A→B 升级/B→A 回滚/失败自动回滚、卸载零残留、deb 安装/doctor/卸载、rpm `--root` 安装/查询/卸载、离线（仅 lo）；`hello` 构建/运行=ENV/PARTIAL；rpm payload 直接运行 gap（WSL rpm 6.0.1 补 payload --version/doctor 0/0/LICENSE/manifest，非 clean OS）。**未完成**：Windows 交互/UAC/安装/升级（用户已手动装好 Win11 Hyper-V BIOS VM `Man-F04-Win11-BIOS`；Lead 正在验收；ISO 已下/待 VM）、C+1 clean VM、Fedora/RHEL、arm64、物理/真机（ENV_BLOCKED）、clean-VM hello/rpm payload 直接运行。**F-04 保持 OPEN**；VM≠真机；不写"F-04 全过"。

---

## 5. EV p13 / readiness c1 / tree-equiv / REL-06 / GL11D-06（独立复核）

- **EV p13**（candidate=E/source=F）：**ok 9**（H3-SOAK-1/2、H2-NIGHTLY、LINUX-AUDIT、COUNTS、MANIFEST、ARTIFACTS、SBOM-LICENSE、VERIFY-AUDIT）；**stale 4**（CONFORMANCE、REALBENCH-DEBUG/RELEASE、ELF-REPRO；tree-equiv）；**missing 1**（EV-H3-OVERNIGHT）；**drift 4**；tree_equiv 4（+COUNTS/MANIFEST 源 F 口径，readiness 记 6）。
- **tree-equiv 逐项复核（本评审意见；仅逐项，不泛化）**：
  | 证据 | 证据 commit | 对 C+1 的适用性 | 接受/边界 |
  |---|---|---|---|
  | CONFORMANCE | 34ce4f98 | `34ce4f98..C`：crates/Cargo.toml/Cargo.lock/dist-linux 0；C→F/E 仅 dist/linux 打包（repair 481）+E 3 文件；**Rust/测试输入 crates/Cargo 与 C+1 完全相同** | **接受**（适用 C+1 代码树；非 C+1 重生成；commit drift 保留；dist/linux 打包变更不参与 Rust 测试；CI/docs/status 差异不 attest） |
  | REALBENCH-DEBUG/RELEASE | 34ce4f98 | 同上；bench 依赖 crates/Cargo/构建 | **接受**（同边界；环境/主机同一台机记录；未在 C+1 重跑） |
  | ELF-REPRO | f4b61818 | `f4b61818..C`：crates/Cargo/dist-linux 0；C→F dist/linux 打包脚本变（repair 481）；Rust/toolchain 输入同 | **接受但附明确限制**：crates/Cargo/toolchain 同；dist/linux 打包脚本在 C+1 已变（ELF 二进制可复现输入未变；**未在 C+1 重跑 bit-identical rebuild**；release.yml 在 C 已有 F-05 hook 变更；commit drift 保留） |
  | COUNTS | C+1 实测（F） | 1749/0/6（tests 1753/6/1747/1749/2）实测于 C+1 源树；**非 tree-equiv** | **接受**（C+1 自身实测；不抄 C/B5；post-C 1756/1750 等不入 C+1） |
  | MANIFEST | E（commit=F） | `E=F+3`（manifest/counts/docs）；资产 commit=E；源 F/标识 E 约定 | **接受**（REL-06 口径；manifest.commit=F 为自引用限制；无未解释漂移） |
  | H2-NIGHTLY | C 树内 12-22 批 | 文件在 C 树；crates 同 C+1；非 tree-equiv | **接受**（C 时代批次；C+1 未变 crates） |
  | H3-OVERNIGHT | 无 | — | **MISSING/OPEN**（IR-24） |
- **REL-06**：C 时 DEFECT（manifest.commit=34ce4f98/1749 与 C 不一致）；**C+1：manifest@E commit=F/tests=1749/candidate_c=C+1；counts@E commit=F 实测；资产/包内 commit=E；E=F+3；源 F/标识 E 约定明确** → **本评审接受 REL-06 关闭（`EVIDENCE_PRESENT`），不再记 DEFECT**；限制：manifest.commit=F（非 E）为约定；若 Lead/用户要求 manifest.commit=E 需 C+2（非必须）；**main manifest 仍 commit=34ce4f98/tests=1769/candidate_c=b1d569b8（C+1 在分支）→ 待 C+1 冻结后 main 对齐（IR-12 残余）**。
- **GL11D-06**：C 时 DEFECT；**C+1：PARTIAL**（tree-equiv 解决证据漂移部分）；**本评审意见：维持 PARTIAL/不能关闭**——F-04 clean Linux VM 41P/12F（环境归因 0 产品缺陷；hello/rpm payload 限制）、C+1 clean VM 未跑、Windows 交互验收中、Fedora/arm64/物理 ENV_BLOCKED；tree-equiv 不替代 clean-VM/真机。**GL11D-06 保持 PARTIAL**。
- **readiness C+1**（`verify-release-readiness-2026-12-23-c1.json`）：**EVIDENCE 4（REL-01、REL-02、REL-06、GL11D-07）/ PARTIAL 21 / MISSING 1（REL-07）/ ENV 4 / BLOCKED 1 / DEFECT 0**；`release_gate_ready=false`、`gate_l=NOT_PASSED`；REL-04→PARTIAL（C clean VM+夹具；C+1 clean VM 未跑）；GL10-S4/GL11D-08 仍 PARTIAL；GL11D-01/02/03/REL-05 ENV_BLOCKED；GL11D-04 BLOCKED；**open_p0 以 p16/main 为准 GAP-25/07/03**（c1 JSON gate.open_p0 字段空，建议 verify 补齐；非实质）；**1.0 未完成/无发布**。
- **IR-04 → `FIXED_AWAITING_REVIEW`**：EV p13 9 ok；4 stale 经逐项 tree-equiv 接受（边界如上）；REL-06/counts/manifest 口径接受；**残余：EV-H3-OVERNIGHT missing（IR-24）、tree-equiv 未在 C+1 重生成、F-04 clean VM 不入 EV、EV-SBOM-LICENSE=C+1 ok、审计深度（IR-22）**；待 Lead/用户接受 tree-equiv 与 H3 后关闭。

---

## 6. IR-22 / IR-23 最终意见

- **IR-22 → `FIXED_AWAITING_REVIEW`**：C+1 已为 **Linux tar/deb/rpm 补 SBOM+LICENSE** 并审计（audit-packages 0；rpm WSL 23 PASS；rpm %{LICENSE}=MITNC；14 文件逐一 hash）；**C 历史无 SBOM 保留/不回填**；**残余限制**：Inno 内部未本地读（仅 CI acceptance/step + digest）；审计 self-consistency（非构建来源/非 clean VM）；rpm 由 WSL 非 clean OS 补；rpm/Inno 未在 clean VM 直接运行。**建议**：若 Lead/用户接受上述限制（F-06 增强留待后续），可关闭 IR-22；本评审记 `FIXED_AWAITING_REVIEW`（不写"全关/无限制"）。
- **IR-23 → `CLOSED_BY_REVIEW`**：独立核对 C+1 = C + dist/linux 10（F）+ 3 文件（E）；**无 B5-R1–R20/R21/R22**；B5 在 main 继续（B5-R22 `cb484e32` 等）与 C+1 分离；C+1 CI 用 candidate-c1 ci.yml（无 B5 CI 改动）；**B5 证据不计入 C/C+1**；后续若需 B5 功能/CI Stage2 blocking 入候选，须 Lead 另定 C+2/新候选（记录）。

---

## 7. F-02 / H3 / 29 例 FI / P0 / GAP-25

- **F-02**：C clean VM 补证 rpm `--root` 安装/查询/卸载；WSL rpm 6.0.1 payload 语义/doctor 0/0；C+1 rpm WSL 23 PASS；余：clean VM payload 直接运行、断电/磁盘真满/只读、离线（VM 层已测，非物理 air-gap）、clean Windows、arm64；Fixture/注入为本地；**F-02 未全关**。
- **H3-overnight（新增 IR-24 [P2]）**：`EV-H3-OVERNIGHT` missing；`-Hours 8` 过夜 8h 未跑（无文件/日期）；H3 soak 5×/3× 与 H2 单批 30 例（12-22 批、C 树内）已跑；**H3 多晚/夜间 soak 保持 OPEN**（不伪造；窗口/owner=主线/Lead）。
- **29 例故障注入**：`verify-fault-injection-cases`: **29 例 executed=0**（P0 损失四类未隔离验证）；**IR-03 OPEN，不 waiver**。
- **P0/GAP**：readiness c1 `gate_l=NOT_PASSED`、无 DEFECT（0）但 PARTIAL 21/MISSING 1/ENV 4/BLOCKED 1；P0 GAP-03/07/25（p16 open_p0）未关；GAP-25 整体（parse/verify1/moves/night soak/multi-machine/entry_alloca）未关；GL-11 未完成；**Gate-L NOT PASSED；1.0 未完成；无发布**。

---

## 8. IR 状态（P7；25 发现）

| IR | 严重度 | P6 | **P7** | 依据 |
|---|---|---|---|---|
| IR-01/02/03 | P0 | OPEN | **OPEN** | Gate-L NOT PASSED；GAP-03/07/25；29/29 FI=0；GAP-25 整体；不 waiver |
| IR-04 | P1 | PARTIAL | **FIXED_AWAITING_REVIEW** | EV p13 9 ok/4 tree-equiv/1 missing/4 drift；REL-06/counts/manifest 接受；余 H3-overnight（IR-24）、tree-equiv 未重生成、F-04、IR-22 |
| IR-05 | P1 | CLOSED | **CLOSED_BY_REVIEW** | C+1 CI run 51203987608 success（linux-full blocking 1636/0/6/144）；C 绑定保留；401 限制接受；GAP-25 整体不关 |
| IR-06 | P1 | OPEN | **OPEN** | F-04：clean Linux VM 41P/12F（环境 1+工具 11、0 产品缺陷）；C+1 clean VM/Fedora/Windows 交互/arm64/物理待；VM 标 VM；真机 ENV_BLOCKED |
| IR-07 | P1 | FIXED_AWAITING_REVIEW | **CLOSED_BY_REVIEW（建议关闭；待 Lead/用户签核）** | C+1 真实包 Windows+Linux SBOM/LICENSE 齐全（rpm %{LICENSE}=MITNC）；发布说明 MITNC/SBOM；C 历史无 SBOM 保留；Inno 内部/自洽限制；F-04 非元数据必要；F-03/F-04/F-02/H3 仍 OPEN |
| IR-08 | P1 | FIXED_AWAITING_REVIEW | **FIXED_AWAITING_REVIEW** | C+1 候选集审计就绪（9 项/Strict/audit-packages/rpm WSL/SBOM）；余 F-04、IR-22 余限、F-02、H3、EV tree-equiv/签核；不写"F-03 全关" |
| IR-09 | P1 | PARTIAL | **PARTIAL** | task-21 已做；L2；R-09/GAP-31 未签；L3 未定；候选 C+1 未冻结发布；F-01 关闭待签核 |
| IR-10 | P2 | PARTIAL | **PARTIAL** | C+1 release/CI API 核；C+1 归档/审计/provenance；GHA 原始日志 401（Linux 按 Lead 接受）；R-06 回填；H3 |
| IR-11 | P2 | PARTIAL | **PARTIAL** | R-06 CI 实跑（C+1 CI windows docs/Conformance/Portable/Smoke）；R-03/BI 单一源、contract-all 重跑待 |
| IR-12 | P2 | PARTIAL | **PARTIAL** | main manifest 仍 commit=34ce4f98/tests=1769/candidate_c=C（C+1 在分支；待冻结对齐）；gate_l/open_p1、22 GAP-07/GAP-31、17 L277、RN L69、candidate-assets 旧节；HANDOFF 205 行/1 H1（单份）；HTML 未变；REL-06/counts/manifest@E 已对齐（C+1） |
| IR-13 | P2 | CLOSED | **CLOSED_BY_REVIEW** | HTML 307,605/`c32f8156…` 未变 |
| IR-14 | P2 | CLOSED | **CLOSED_BY_REVIEW** | HANDOFF 205 行/52,405 字符/1 H1（单份；无旧副本）；再追加即重开 |
| IR-15 | P1 | CLOSED | **CLOSED_BY_REVIEW** | C+1 CI run 51203987608（linux-full blocking+audit notice）；C 绑定保留；401 限制接受；GAP-25 整体不关 |
| IR-16 | P2 | FIXED_AWAITING_REVIEW | **FIXED_AWAITING_REVIEW** | 17 L277、RN L69、22 GAP-07、ENV 分级（c1 open_p0 空字段）、probe JSON、candidate-assets 旧节 |
| IR-17 | P2 | CLOSED | **CLOSED_BY_REVIEW** | GAP-33；F9；路由 |
| IR-18 | P2 | CLOSED | **CLOSED_BY_REVIEW** | D107 一致集在 C+1 成立（9 项/Strict/provenance/审计/归档）；F-03 Linux 在 C+1 含 SBOM；F-04 另计 |
| IR-19 | P2 | CLOSED | **CLOSED_BY_REVIEW** | C+1=E=6881e9a3（源 F=1f0e715c）>C=b1d569b8；scope diff 核对；C 归档保留；B5 不入 |
| IR-20 | P1 | CLOSED | **CLOSED_BY_REVIEW** | 污染→恢复→verify 复审；C 归档/证据保留；再污染即重开 |
| IR-21 | P2 | CLOSED | **CLOSED_BY_REVIEW** | C+1 F-05：release 51212950776 success；9 项一致；portable 新+provenance；Strict/audit 0；归档；限制（self-consistency/Inno/Linux 内部/rpm WSL/rolling dev-latest） |
| IR-22 | P2 | OPEN | **FIXED_AWAITING_REVIEW** | C+1 Linux tar/deb/rpm SBOM+LICENSE 落位（audit-packages 0；rpm WSL 23 PASS）；C 历史无 SBOM 保留；余 Inno 内部未读、self-consistency、rpm WSL 非 clean；F-06 或接受限制 |
| IR-23 | P2 | OPEN | **CLOSED_BY_REVIEW** | C+1=C+dist/linux 10+3；无 B5-R1–R22；B5 在 main 分离；B5 证据不入 C+1；若纳入需 C+2/Lead 另定 |
| **IR-24** | **P2（新）** | — | **OPEN** | H3-overnight/多晚 soak 缺（EV-H3-OVERNIGHT missing；-Hours 8 未跑；H3 5×/3×、H2 单批 30 例已有）；不伪造 8h；owner=主线/Lead 窗口 |
| **IR-25** | **P2（新）** | — | **OPEN** | verify C+1 full-audit md §2 表 provenance 6,205B（C 值）vs 实际 C+1 6,213B/`50182398…`（JSON/archive/integrity 正确）；文档笔误；建议更正；非阻断 |

**计数**：`CLOSED_BY_REVIEW` **11**（P1 4：IR-05/15/20/**IR-07（建议待签核）**；P2 7：IR-13/14/17/18/19/21/23）；**P0 0 关闭**；`FIXED_AWAITING_REVIEW` 4（IR-04、IR-08、IR-16、IR-22）；`PARTIAL` 4（IR-09、IR-10、IR-11、IR-12）；`OPEN` 6（IR-01/02/03 P0；IR-06 P1；IR-24、IR-25 P2）；共 **25 发现**。**Gate-L NOT PASSED；1.0 NOT COMPLETE；NOT READY TO RELEASE；P0 不 waiver；L2；候选 C+1 未宣告通过/未发布。**

---

## 9. 候选 C+1 收口清单 / 待办

**已达成（独立核）**：C+1=E（源 F）固定；C+1=C+dist/linux 10+3，无 B5/crates/CI；release 51212950776 success；CI 51203987608 success；9 项一致归档；Strict/audit-packages 0；WSL rpm 23 PASS；Windows+Linux SBOM/许可（C+1）；rpm `%{LICENSE}`=MITNC；counts 实测 1749/0/6；manifest/counts@E 源 F 对齐；EV p13 9 ok；readiness c1 0 DEFECT（REL-06/GL11D-07 EVIDENCE）；C 归档保留；dev-latest 覆盖后以归档为 C+1 载体；B5 不入。
**未达成/待办**：
- [ ] **F-04**：C+1 clean VM（Ubuntu cloud image/Fedora/RHEL）、Windows 交互/UAC 安装/升级/回滚（Win11 已装，Lead 验收中）、clean-VM hello/rpm payload 直接运行、arm64、物理/真机（ENV_BLOCKED）；F-04 完成前 **F-03/F-04 不关**。
- [ ] **F-01 签核**：Lead/用户确认关闭 F-01（建议）；C 历史无 SBOM/Inno 内部/自洽限制入册。
- [ ] **H3-overnight**（IR-24）：多晚/8h 窗口；EV-H3-OVERNIGHT。
- [ ] **EV tree-equiv/REL-06/GL11D-06 签核**：接受逐项（本评审已出意见）；GL11D-06 保持 PARTIAL；EV-H3-OVERNIGHT。
- [ ] **C+1 冻结/主 manifest 对齐**：Lead 决定候选 C+1（E=6881e9a3）冻结；main manifest/candidate_c 对齐 C+1（当前 main=commit 34ce4f98/tests 1769/candidate_c=b1d569b8）；C+1 11 项/index/22/17/RN/ENV 分级/probe/candidate-assets 清洗。
- [ ] **F-02 余项**（断电/磁盘真满/离线/clean Windows/arm64/Inno 完整）；**29 例 FI**（0/29）；P0。
- [ ] **IR-22 限制接受或 F-06 增强**（Inno 内部/rpm WSL/自洽）；**IR-25** 文档笔误修正。
- [ ] **L2/L3、R-09/GAP-31、GAP-25 整体、GL-11、1.0 NPU 32a/32b、真机 ENV_BLOCKED**；**不宣告 Gate-L/1.0/发布**。

---

## 10. 需 Lead/用户决策

1. **F-01 关闭**：是否接受 C+1 真实包 SBOM/许可 + C 历史无 SBOM/Inno 内部/自洽限制，签核关闭 F-01（本评审建议可关；IR-07 待签核）。
2. **候选 C+1 冻结与载体**：冻结 E=`6881e9a3`（源 F=`1f0e715c`，base C=`b1d569b8`）；main manifest/candidate_c 对齐；C+1 归档/证据索引；是否保持 C 与 C+1 双档。
3. **tree-equiv 接受**：CONFORMANCE/REALBENCH×2（适用 C+1 代码树）、ELF-REPRO（附 C+1 dist/linux 打包变更/未重跑限制）、COUNTS 实测、MANIFEST 源 F；**REL-06 接受关闭**；**GL11D-06 维持 PARTIAL**；EV-H3-OVERNIGHT 保持 OPEN。
4. **F-03/F-04 关闭顺序**：F-04（C+1 clean VM/Fedora/Windows 交互/arm64/物理）+ F-02 余项 + H3-overnight + IR-22 限制 + 独立/Lead 签核后再关 F-03；F-04 环境项（Win11/ISO 已就绪）时间。
5. **IR-22**：接受限制（Inno 内部/rpm WSL/自洽）或 F-06 增强；**IR-25** verify 文档更正；**IR-12/16** 残余清洗。
6. **P0/29 例 FI**：隔离环境执行窗口；不 waiver；GAP-25 整体/GL-11/1.0 范围。
7. **L2/L3、R-09/GAP-31 签核**；真机/物理 ENV_BLOCKED 如实；NPU 32a/32b。

---

## 11. 在途/限制/诚实声明

- **在途**：F-04 Windows 交互验收（Lead；Win11 VM `Man-F04-Win11-BIOS`）；Fedora/C+1 clean VM（verify 恢复）；C+1 冻结/main manifest 对齐（Lead）；H3-overnight；F-02 余项；29 例 FI。
- **未覆盖/限制**：Inno 内部未读；rpm 由 WSL 非 clean OS 补（clean VM rpm2cpio 工具限制）；审计 self-consistency（非构建来源/非 clean VM）；tree-equiv 非 C+1 重生成；C 历史无 SBOM 不回填；dev-latest 已被 post-C+1 release 覆盖（以归档/审计/provenance 为准）；GHA 原始日志/artifacts 401（Linux 按 Lead 接受）；L3 未定；真机 ENV_BLOCKED；`-portable` 命名 quirk 保留。
- **本评审未跑**：cargo/check/QEMU/VM/构建/安装器/WSL；未改被审对象/C/C+1/归档；只读归档/JSON/git/API；只写 `docs/l9.5/independent-review-*`；无 token。
- **不作为通过依据**：VM≠真机/clean VM≠物理；self-consistency≠构建来源/签名；候选 C+1≠Gate-L/1.0/发布；B5 证据不计入 C/C+1；dev-latest≠C+1。
- **结论**：**Gate-L NOT PASSED；1.0 NOT COMPLETE；NOT READY TO RELEASE；无发布；P0 不 waiver；L2；候选 C+1（E=6881e9a3/源 F=1f0e715c）发布面一致可审计，但 F-04/F-03/F-02/H3/P0 未完成，不宣告通过。**

---

## 12. Lead 签核与收尾（2026-12-23，P7 后；记录）

- **F-01 关闭（IR-07 → `CLOSED_BY_REVIEW`）**：Lead 签核，带已记录限制——C 历史无 SBOM 不回填、Inno 内部未读、审计 self-consistency；F-04 非 F-01 元数据必要。**F-03/F-04/F-02/H3/29 FI/P0 仍 OPEN**。
- **候选 C+1 冻结：E=`6881e9a3`（源 F=`1f0e715c`，base C=`b1d569b8`）**；C 归档 `Man大文件\candidate-C-b1d569b8` 保留；**C+1 载体=`Man大文件\candidate-c1-6881e9a3`**；dev-latest 不再作 C+1/C 载体；**B5-R1–R22 不入 C+1**。
- tree-equiv 逐项接受、REL-06 关闭、GL11D-06 维持 PARTIAL。
- F-04 Windows 用户已装 Win11（Hyper-V BIOS VM `Man-F04-Win11-BIOS`），Lead 正在跑 full/Inno/portable/离线验收；Fedora/C+1 clean VM verify 恢复；**F-04 证据到位后再复核 F-03/F-04 关闭意见**。
- 本报告 P7 结论（关闭 11、P0 0、F-01 建议→已签核关、C+1 收口就绪）**保持有效**；不宣告 Gate-L/1.0/发布；P0 不 waiver；L2。

---

## 13. P8 增量（2026-12-23 11:3x）：F-04 clean Win11 发现 `uuid.lib` 缺失（IR-26 [P1]、IR-27 [P2]；非完整 P8 复评）

> 详证：`independent-review-f04-windows-uuidlib-2026-12-23.md`；矩阵 P8 增量；状态 v7；候选 C §10；复评计划 §15。

- **新阻断**：clean Win11 LTSC 26100（Hyper-V Gen1，离线）C+1 full/Inno `--version`/`doctor` 0/0/`new`/`--check`/Inno 安装卸载零残留 PASS；**`lanc build hello` FAIL：`lld-link: could not open 'uuid.lib'`**；portable slim 无系统 LLVM 属预期。根因：`dist/package.ps1` `-notmatch 'd\.lib$'` 误排 `Uuid.Lib` 及 27 个 SDK release lib（`um\x64` 共 28 个 `d.lib$` release lib）；本评审独立核：C+1 full zip `cc9a3e62…` uuid=0/d.lib=0（436 libs）、C full zip `71f1f384…` 亦 uuid=0、SDK Uuid.Lib 存在 8,969,608B、过滤在 E=当前树未修。
- **新增**：**IR-26 [P1]**（C/C+1 Windows full/Inno 缺 `uuid.lib`；F-04 Windows 未通过；C+1 不能当 release-ready；C+2 待 Lead 定）；**IR-27 [P2]**（审计/CI clean-PATH 未检出；GHA runner 系统 SDK 掩盖；需 clean-SDK link smoke/断言 SDK release libs 齐全）。
- **状态**：**F-03/F-04 保持 OPEN（IR-08 FIXED→重开 OPEN；IR-06 OPEN）**；**F-01 保持 Lead 签核关闭（IR-07；元数据不受影响）**；IR-18/19/21/22/23 的 C+1 一致性/身份/F-05/Linux SBOM/B5 排除结论保留（C+1 仍非 release-ready）；C/C+1 归档保留为缺陷证据；**计数 27 发现/关闭 11/FIXED 3/PARTIAL 4/OPEN 9**；F-02/H3/29 FI/P0/GAP-25/GL-11/1.0 仍 OPEN。
- **P8 复评触发**：`package.ps1` 修复→重打 full/Inno→clean Win11 复测→**C+2（Lead 定；无 B5/crates/CI）**→9 项/Strict/审计（含 SDK lib/clean-SDK link smoke）→verify/independent；F-04 其余（升级/回滚/持久/Inno 内部/C+2 clean VM/Fedora/arm64/物理）；不宣告 F-04 通过/候选发布；不宣告 Gate-L/1.0/发布；P0 不 waiver；L2。
