# 候选 C（`b1d569b8`）EV 证据对齐 / 重生成计划（verify-release；2026-12-22 22:3x）

> 角色：并行 AI-2 `verify-release`（task-14 续）。Lead：候选 C 冻结 = `b1d569b8`；④ EV 重生成/readiness 对齐 C。本文件只读核对 EV 计划（`scripts/verify-evidence-regen-plan.ps1 -CandidateCommit b1d569b8` → `verify-evidence-regen-plan-2026-12-22-p9.json`），**不生成/不替换主线证据**（所有权：conformance/real-bench/H3/H2/elf-repro/counts/manifest 属主线/修复线）；EV 重生成由主线 M-01 或 Lead/independent 决策；本线核对与复审。

## 1. EV p9（candidate=C=b1d569b8）结果

- `items=14 / stale=9 / ok=3 / missing=2 / drift=6`。
- **ok 3**：`EV-H3-SOAK-1`、`EV-H3-SOAK-2`、`EV-ARTIFACTS`。
- **stale 9**：`EV-CONFORMANCE`、`EV-REALBENCH-DEBUG`、`EV-REALBENCH-RELEASE`、`EV-H2-NIGHTLY`、`EV-ELF-REPRO`、`EV-LINUX-AUDIT`、`EV-COUNTS`、`EV-MANIFEST`、`EV-VERIFY-AUDIT`。
- **missing 2**：`EV-H3-OVERNIGHT`、`EV-SBOM-LICENSE`。
- **drift 6**：`conformance-report commit=34ce4f98`、`real-bench-report commit=34ce4f98`、`real-bench-report-release commit=34ce4f98`、`linux-host-audit commit=30c05ef6`、`linux-elf-repro commit=f4b61818`、`manifest.commit=34ce4f98`（均 ≠ C=b1d569b8）。
- 对比：p7/p8（candidate=旧 HEAD/987310eb）→ p9（candidate=C）stale 仍 9、ok 仍 3；**差异集中在 commit 绑定**（M-01 `9f5383d7` 在树 `34ce4f98` 重生成；C 树 crates 未变）。

## 2. 关键事实：M-01 证据树与 C 的代码树等价

- `git diff --stat 34ce4f98..b1d569b8 -- crates Cargo.toml Cargo.lock targets` → **空**（无差异）。
- 即 34ce4f98 之后到 C 的提交仅涉及 docs/dist/scripts/CI/release.yml/状态（F-02 Linux/Windows 安装器、release hook 等），**crates/Cargo/Cargo.lock/targets 零改动**；测试数（Windows 1749/6/146；R6 oracle）与 M-01 重生成数值（conformance 15/0、real-bench、H3×2、elf-repro、counts）在 C 代码树上应一致（未在 C 重跑；**本线未验证重跑数值，仅树等价事实**）。
- `linux-host-audit`（30c05ef6）与 `linux-elf-repro`（f4b61818）**早于 M-01**（9f5383d7）；EV p9 仍记其旧 commit → 需按 C 新生成或明确豁免（非本线所有）。

## 3. 对齐选项（交 Lead/independent/主线；不替其决策）

1. **树等价 attestation（推荐若时间紧）**：Lead/independent 记录"34ce4f98 与 C=b1d569b8 的 crates/Cargo/Cargo.lock/targets 零差异；M-01 证据（conformance/real-bench/H3/H2/elf-repro/counts）数值适用于 C 代码树；commit 字段保留 34ce4f98 并注明树等价"；`manifest.commit` 更新为 C/或注明；linux-host-audit/elf-repro 旧 commit 单独说明/重生成。**仍不改证据文件**（须主线/修复线 owner）。
2. **在 C 上重跑 M-01/证据（最严谨）**：主线在 C（或 C 等价树）重生成 8 项 + 更新 manifest.commit=C + linux-host-audit/elf-repro 对齐；本线随后复跑 EV → 目标 stale 0/ok 尽量多、drift 0；耗时约全量门/证据 15–20min+。
3. **混合**：核心 3–4 项（conformance/real-bench/counts/manifest）在 C 重生成，其余走树等价 attestation；EV 验收断言以 Lead/independent 定。

## 4. readiness 对齐（p17）

- `scripts/verify-release-readiness.ps1`：候选 commit 优先读 **HANDOFF §候选 C 冻结**（`b1d569b8`）；本地 dist/out 的 pre-audit commit（0c7224aa）单列 `local_preaudit_commit`（local zips 仅 pre-audit，不再冒充候选）；REL-02 gaps 写清 C 冻结/F-03 在 C 全量审计/F-04 部分（GHA clean-runner smoke@C）/F-01/F-03 OPEN；GL10-S4/GL11D-08 加 C clean-runner 部分证据与剩余 F-04 项；GL11D-07 3 绿/blocking/IR-05/15 FIXED_AWAITING_REVIEW。
- p17 预期：`REL-01=EVIDENCE_PRESENT`、`REL-02=EVIDENCE_PRESENT`、`GL10-S4=PARTIAL`、`GL11D-07=PARTIAL`、`GL11D-08=PARTIAL`、`REL-04=MISSING`、`REL-06=DEFECT`、`GL11D-06=DEFECT`；DEFECT 2（证据/元数据 commit 漂移，EV 对齐解决后复评）；不关 Gate-L/1.0；不写通过。

## 6. 23:xx 更新：EV 在 C 重生成（p11）——verify/fix 侧已绑定 C；主线项树等价/夜间项待

- **Lead 夜间授权**（用户“都允许…解决不了留明早”）：EV 在 C 重生成、云镜像/F-04、F-03 在 C；修复 AI 暂停；C 固定 b1d569b8；B5 不入 C。
- **EV p11（candidate=C；HEAD beeeb604；`verify-evidence-regen-plan-2026-12-22-p11.json`）**：**items=14 stale 7 / ok 6 / missing 1 / drift 5**。
  - **ok 6**：EV-H3-SOAK-1/2；**EV-LINUX-AUDIT**（C worktree 只读重跑 `linux-host-audit.json`：git_head=`b1d569b8`；rs=180/test_files=121/cfg_windows=86/test_attrs=1864/#ignore=11；wsl available）；**EV-ARTIFACTS**（C 9 项审计，dev-latest；非本地 pre-audit）；**EV-SBOM-LICENSE**（C SBOM/许可审计；Windows SBOM MITNC；Linux LICENSE MITNC、**tar/deb 无 SBOM**、rpm/Inno 内部未读；F-01 仍 OPEN）；**EV-VERIFY-AUDIT**（readiness canonical 对齐 C：`candidate.frozen_short=b1d569b8`；HEAD=post-C 文档；当前 EVIDENCE 2/PARTIAL 20/DEFECT 2（GL11D-06/REL-06 为 EV 对齐项））。
  - **stale 7**：EV-CONFORMANCE、EV-REALBENCH-DEBUG/RELEASE、EV-H2-NIGHTLY、EV-ELF-REPRO、EV-COUNTS、EV-MANIFEST。
  - **tree_equiv 6**：CONFORMANCE、REALBENCH×2、ELF-REPRO、COUNTS、MANIFEST（证据 commit 34ce4f98/f4b61818 与 C 在 crates/Cargo.toml/Cargo.lock/targets 零差异 → 数值适用 C 树；commit 字段仍旧，drift 5 即此绑定）。
  - **missing 1**：EV-H3-OVERNIGHT（`-Hours 8` 过夜；需夜间窗口/主线，如实未跑）；**H2-NIGHTLY** 旧批 12-20 需新批（mainline）。
  - **决策（Lead/independent/mainline owner）**：接受树等价 attestation（代码零差异）或主线在 C 重生成 M-01/manifest；H2/H3 夜间项留明早/夜窗；本线未改主线证据/manifest；readiness 的 GL11D-06/REL-06 在 manifest/证据 commit 对齐前仍 DEFECT。
- **IR-12/16 残余同步**：IR-12（审计深度）→ 本次 self-consistency 限制已记（Linux SBOM 缺、rpm/Inno 内部未读、GHA 日志 401、F-04 部分）；IR-16（VM 部分证据）→ C 的 GHA clean-runner 安装/卸载 smoke（virtual/online/scripted）+ 云镜像 clean Linux VM 进行中；真机/物理/交互 UAC/Windows ISO 仍 ENV_BLOCKED/待用户；IR-22/IR-23 已在新评审。
- **边界**：EV 重生成仅 verify/fix 侧（ARTIFACTS/SBOM/VERIFY/LINUX-AUDIT）；mainline 项未动；不宣告 EV 全清；不写通过。

## 7. 02:xx 更新：EV p12（H2 新批 → OK；counts 变 post-C 不入 C）+ 逐项 tree-equiv attestation

- **EV p12**（`verify-evidence-regen-plan-2026-12-22-p12.json`；candidate=C；HEAD fbc73002；evidence 在主线夜更中）：**items=14 ok 7 / stale 6 / missing 1 / drift 5**。ok 7=H3-SOAK-1/2、**H2-NIGHTLY**（新批 `h2-nightly-2026-12-22.json` 在 C 树内；30 cases seed 2026122201；2/2；650.0s；exit 0；旧 12-20 批保留；EV 脚本改为取最新批）、LINUX-AUDIT、ARTIFACTS、SBOM-LICENSE、VERIFY-AUDIT；stale 6=CONFORMANCE、REALBENCH×2、ELF-REPRO、COUNTS、MANIFEST；missing 1=H3-OVERNIGHT（OPEN/time）；tree_equiv 5=CONFORMANCE、REALBENCH×2、ELF、MANIFEST；drift 5。
- **EV-COUNTS 重要更正**：C 口径=**1749 passed + 6 ignored**（旧快照 34ce4f98/f2cc0638：tests 1753/ignored 6/passed 1747/gate_expected 1749；crates 同 C）；主线在 B5-R2/R3 后把 `evidence-counts.json` 更新为 **post-C**（工作树 commit `bed8fdb6`：tests 1756/ignored 6/passed 1750/gate_expected 1752；HEAD 1755/1749）→ **post-C 计数不得记入 C（IR-23）**；EV-COUNTS 当前 STALE/非 tree-equiv；C-bound 快照或旧快照 attestation 由 Lead/independent 定。
- **逐项 tree-equiv attestation**（`verify-candidate-c-tree-equiv-attestation-2026-12-22.{md,json}`；供 independent）：evidence `34ce4f98`/`f4b61818` 的 `..C` diff 均 51 文件；**crates 0 / Cargo.toml+Cargo.lock 0 / dist/linux 0**；scripts 仅 `verify-release-readiness.ps1`；dist/windows 3；.github 2；docs 38；status 1；crates 子树 `09c077b0…`、Cargo.toml `4f961616…`、Cargo.lock `18015eac…`、dist/linux `6ca8b51e…` 相同；根 tree 不同；`targets/`/`.cargo/` 未跟踪；逐项：CONFORMANCE/REALBENCH×2/ELF = 适用 C 代码树；COUNTS = 仅旧快照适用、当前 post-C 不入 C；MANIFEST = **不覆盖**（C 树内 manifest.commit=34ce4f98/tests=1749/updated 21:15:15；REL-06/GL11D-06 仍 DEFECT）；H2 = C 树内新批（非 tree-equiv）；H3-OVERNIGHT = 无 attestation/OPEN；EV-SBOM-LICENSE：C=OK-with-limitation；C+1 待 repair 481/Lead。**不泛化；接受与否归 independent/Lead。**
- **C+1**：repair task-20（Linux SBOM）在 HEAD `fbc73002` 记录完成待门后提交；C+1 由 Lead 明早定；C 固定；C 的 Linux tar/deb 仍无 SBOM。
- **F-04**：clean Linux VM（Ubuntu 24.04；QEMU TCG；离线 `-nic none`）41 PASS/12 FAIL；安装/升级/回滚/卸载/deb/rpm --root 通过；hello 链接受 TCG ld.lld segfault / WHPX llvm-as SIGILL 限制（非 C 缺陷）；Windows 交互/ISO 待明早；见 `verify-f04-clean-vm-2026-12-22.*`。

## 5. 边界

- 只读：未改 evidence/*.json、manifest、crates、CI、dist；未重跑 M-01/全量门；EV 重生成属主线/修复线 owner；本文件是计划/对齐，不是"EV 已重生成"；候选 C 固定 b1d569b8；post-C（8e24c6b7+）不混入 C；F-01/F-03/F-04/F-05/IR-21 关闭由 independent/Lead；不写通过。
