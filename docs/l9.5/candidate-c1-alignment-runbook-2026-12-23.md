# 候选 C+1 对齐 runbook（2026-12-23 晨间用；尚未执行）

> Lead 预备；**C+1 尚未创建/未冻结**；是否执行由用户晨间决定（选项①）；若选选项②则按 `docs/l9.5/morning-summary-2026-12-23.md` §4 的书面限制路径。**不得从 B5 head 建 C+1**；B5-R1–R6 不入 C/C+1（IR-23）；候选 C=`b1d569b8` 归档不动。

## 1. 基线

- **C = `b1d569b8`**（归档 `Man大文件\candidate-C-b1d569b8`）。
- **修复 commit**：`95052050`（仅 `dist/linux/*`，Linux tar/deb/rpm SBOM+LICENSE）、`47ae162e`（仅 docs/证据/C+1 请求）；已验证可 cherry-pick 到 C。
- **C+1 起点**：从 `b1d569b8` 建分支（如 `candidate-c1`）；**只** cherry-pick `95052050`、`47ae162e`；**不要**从 `main`/B5 head 建；不要带入 `crates/`、`ci.yml`、`check.ps1`、B5 代码。
- 校验：`git diff --name-only b1d569b8..HEAD` 仅允许 `dist/linux/**`、`docs/**`、manifest/EV/counts/证据文件；`git diff b1d569b8..HEAD -- crates .github/workflows/ci.yml scripts/check.ps1` 必须为空；`git diff b1d569b8..HEAD -- dist` 只有 repair 481 的 `dist/linux`。
- **manifest/EV 基线取 C 树**（`git show b1d569b8:status/manifest.json` 等），**不要抄 main/B5 的 manifest**（当前 main 有 B5 batch 字段/1754 计数）；C+1 只反映 C+1 自身。

## 2. 必须对齐的字段/文件（以 C 树为基）

| 文件 | 字段 | C+1 要求 |
|---|---|---|
| `status/manifest.json` | `commit` | = C+1 full（不再停留 34ce4f98；C 树的 34ce4f98 是 REL-06 根因之一） |
| | `tests` | **C+1 实测**（不得抄 C 1749 或 B5 1751–1754） |
| | `updated_at`、`candidate_c`、`f05`、`linux_full_ci`、`evidence_reports`、`gates`/`open_p0`/`open_p1` | 反映 C+1；**不新增 B5 batch 字段**；Gate-L/open 状态不夸大 |
| | `worktree_clean`/`worktree_notes`/`docs_commit` | 与实际一致（C+1 分支/证据 commit） |
| `docs/l9.5/evidence-counts.json` | `commit`、`generated_at`、`totals`/`method` | **C+1 实测**；绑定 C+1；不得沿用 1758/1752/1754 等 B5 值；格式按现有 schema |
| `docs/l9.5/verify-release-readiness-2026-12-22*.json` | `candidate.frozen_short`、`git.head`、EV/readiness 计数、`license_sbom`/`manifest_consistency` | 新增 C+1 版本（如 p19）；候选=C+1；F-01/F-03/F-04/IR-22/IR-23 未关如实；EV-MANIFEST/COUNTS/H3 状态按 C+1 实测/attestation |
| `docs/l9.5/verify-evidence-regen-plan-2026-12-22*.json` | `candidate.commit`、`items`、`tree_equivalence`、`c_evidence` | C+1 版本；逐项（CONFORMANCE/REALBENCH/ELF/H2/COUNTS/MANIFEST/H3）；**H3-overnight missing 保持 OPEN**（不 waiver）；EV-SBOM-LICENSE 随 C+1 真实包复审 |
| `docs/l9.5/verify-f03-*` / `docs/l7/release-candidate-assets-2026-12-22.md` / `release-candidate-audit.md` | C+1 审计/资产/归档条目 | 新建/追加 C+1 段；**不回填 C**；C 归档保留 |
| `status` 共享/三环/17/22 | C+1 引用/证据 | 由 Lead/主线按规则更新；不写“Gate-L 通过/1.0 完成/发布” |

- **independent 文件**（`docs/l9.5/independent-review-*`）只由 independent 在 task-21 更新；Lead/其他人不代写。
- 不把 post-C 实验 `47ae162e`（含 B5-R4）证据记入 C+1；repair 481 的真实构建证据（47ae162e post-C 实验）可**引用**为“修复真实构建验证”，但 C+1 仍需自身 release/9 项/审计/归档。

## 3. C+1 counts/证据（实测）

1. 在 C+1 分支上跑计数/全量门（与主线 B5 门协调锁；门中只读；不抢门）：
   - `scripts/check.cmd` 全量门；记录 passed/failed/ignored/rows/wall；**以 C+1 实测为准**（C 为 1749/0/6/146；C+1 若只加 dist/linux 语言测试数应不变，但必须实测，不推断）。
   - QEMU 8/8（若门包含）；H2 新批/ H3 等按现有 runbook；**H3-overnight 8h 若未跑仍 OPEN**。
2. 生成/更新 `evidence-counts.json`（commit=C+1）；更新 manifest/EV/readiness（C+1）。
3. 定向 Linux 包审计：`install-verify-artifacts -Strict -AuditLinuxInternals -ExpectCommit <C+1>`；`python3 dist/linux/audit-packages.py --tar … --deb … --rpm … --sums SHA256SUMS-linux --expect-commit <C+1> --json …`；WSL `scripts/verify-linux-rpm-wsl.sh`（无 allow；SBOM 两路径/14 文件/`%{LICENSE}`/doctor/--root）。
4. 构建/证据：C+1 release（`workflow_dispatch` 于 C+1 分支；`release.yml` 已确认有 workflow_dispatch；**不要 push 纯 C+1 到 main**）；核 9 项同 C+1、Strict findings=0、provenance commit=C+1/run/sums/audit0/is_signed=false/is_release=false；归档 `Man大文件\candidate-C1-<commit>` 或等价（含 9 项+ARCHIVE-SHA256）。
5. `.github/workflows/release.yml` 仅在 C+1 release 成功后可决定是否把修复传播到 main（那是 B5/post-C 另事；不属于纯 C+1；需 Lead/用户决定）；C+1 分支不包含 B5 CI 改动。

## 4. 复审/关闭顺序

1. verify 按 P5 §19.2 V-481-1/2/3 对 C+1 全 9 项复审（含 `-AuditLinuxInternals`、audit-packages、WSL rpm、manifest/EV/counts、归档/clean-VM 证据）；C 与 C+1 分开，不回填 C。
2. **independent task-21** 只读复核（Lead 发“启动 task-21” + C+1/选项②/F-04/EV 就绪）；输出报告+矩阵/状态/候选 C 收口；不代签。
3. F-01/F-03：C+1 真实包 SBOM 齐全 + F-03 全量审计 + EV/manifest 对齐 + F-04/independent/Lead 签核后才谈关闭；**F-04 未完成前不关**。
4. 若走选项②：F-03/F-01 关闭意见须显著标注“Linux tar/deb 无 SBOM，仅 manifest/LLVM；F-03 非全关”，并由 Lead/用户书面接受；不得写“F-03 全关”。

## 5. 风险/注意

- **不要**把 B5 的 counts/commits/CI 改动带入 C+1；B5-R1–R6 只作为主线进展，与候选分离（IR-23）。
- **不要**用 `dev-latest` 当前资产当 C/C+1（滚动；现=B5-R5 集）；以 C/C+1 归档/release 记录为准。
- manifest 的 `commit=34ce4f98`（C 树）是 REL-06/GL11D-06 DEFECT 根因之一；C+1 必须改为 C+1 才能关闭 EV-MANIFEST/REL-06 相关项；只改 manifest 不够，需 C+1 自身重测/审计/独立签核。
- H3-overnight 8h、F-04 Windows 交互/UAC、Fedora/RHEL/arm64/物理、真机、管理员权限项：保持 OPEN/ENV_BLOCKED/搁置；不伪造、不越权。
- 选项①失败/不执行时：明早记录选项②限制；F-01/F-03 不提前关闭；C 仍可作 F-04 载体/归档。
- 边界：C+1 未创建；Gate-L 未过；1.0 未完成；无发布；P0 不 waiver；L2。
