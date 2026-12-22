# 候选 C（`b1d569b8`）EV stale/drift 逐项 tree-equiv attestation（verify-release；供 independent 复核；**非泛化等价**）

> 角色：并行 AI-2 `verify-release`（task-14）。Lead 决策（22:5x/23:xx）：**接受 tree-equiv attestation 待 independent 复核**；逐项列出证据 commit、`git diff --name-only <evidence>..C` 路径、是否触及 crates/dist/scripts/构建输入、tree hash、对 C 适用性；**不接受泛化等价**；C 固定 `b1d569b8`；**EV-H3-OVERNIGHT missing 保持 OPEN/time**；EV-SBOM-LICENSE 对 C/C+1 写清；B5-R1/R2/R3 及后续 post-C 不入 C（IR-23）；不改主线证据/manifest/CI/核心/归档。
> 证据 JSON：`verify-candidate-c-tree-equiv-attestation-2026-12-22.json`；关联：`verify-candidate-c-ev-alignment-2026-12-22.md`、`verify-evidence-regen-plan-2026-12-22-p11.json`、`verify-sbom-license-audit-b1d569b8-2026-12-22.*`、`verify-f03-candidate-c-full-audit-2026-12-22.*`。
> **性质**：只用 Git 对象事实（tree/blob hash、路径 diff）做只读 attestation；**未重生成/未改** conformance/realbench/elf/counts/H2/manifest；**不**宣告 EV 全清/F-01/F-03 关闭；接受与否归 independent/Lead。

## 1. C 与证据 commit 的 Git 事实

- **C = `b1d569b8`**（full `b1d569b8545131db54d76f730e8bdebe52209d3d08fdab420fbbbd1bc71a19b2`）；根 tree = `2e0d472ef3f93b37939793b5adf1a45e7ed9953a7ff9863c4a699d300221eb81`；`crates` 子树 = `09c077b04aa44cd7db948c601e096ad9cbb823a0f0ff3c4878285b649c7dd765`；`Cargo.toml` blob = `4f961616f778ddc7754a2ddeadce232106d0abb0195ee9b645ba135e5c2b9438`；`Cargo.lock` blob = `18015eac93dcf8076e2e9c6ece13d8fea4e0ecc2c647f54b192c68ced8bddc41`；`dist/linux` 子树 = `6ca8b51eb1585ba8a1252da92593c24b58a4bb9dc967cf74acc01f58d17bd171`。`targets/` 与 `.cargo/` 在 C **未跟踪（不存在）**；`targets` 不是 C 的构建输入。
- 两个证据 commit 均为 C 祖先：
  | 证据 commit | tree | `crates` | `Cargo.toml` | `Cargo.lock` | `dist/linux` | `dist/windows` | `scripts` | `.github` |
  |---|---|---|---|---|---|---|---|---|
  | `34ce4f98` | `4483c8ab…a6603` | = C（`09c077b0…`） | = C | = C | = C（`6ca8b51e…`） | 不同（`bd60f4be…`） | 不同（`892eb215…`） | 不同（`9fa68b65…`） |
  | `f4b61818` | `6fb46182…4659` | = C | = C | = C | = C | 不同 | 不同 | 不同 |
- **`git diff --name-only 34ce4f98..b1d569b8` = 51 文件**；`f4b61818..b1d569b8` 同为同一组 51 文件（完整清单见 JSON `diff_paths`）。分类（两 commit 相同）：**crates 0 / Cargo.toml+Cargo.lock 0 / 构建相关其它 0 / dist/linux 0**；dist/windows 3（`install.ps1`、`install-upgrade-smoke.ps1`、`inno-upgrade-smoke.ps1`）；scripts 1（**仅 `scripts/verify-release-readiness.ps1`**）；.github 2（`ci.yml`、`release.yml`）；docs 38；status 1（`status/manifest.json`）；其它 0。
- 结论（仅代码/构建输入）：`34ce4f98`/`f4b61818` 与 C 的 **Rust 代码树（crates）+ Cargo.toml/Cargo.lock + Linux 构建脚本/资源（dist/linux）完全相同**；差异仅在 Windows 安装器/冒烟脚本、CI/release workflow、readiness 脚本、docs/status/HANDOFF。**根 tree 不同**（`4483c8ab…`/`6fb46182…` ≠ `2e0d472e…`）。

## 2. 逐项判定（只对以下逐项适用；不泛化）

| EV 项 | 证据 | 证据 commit / 时间 | `<ev>..C` 触及 | 对 C 适用性 / attestation | 边界（必须保留） |
|---|---|---|---|---|---|
| **EV-CONFORMANCE** | `docs/l9.5/conformance-report.json` | `34ce4f98` / 2026-12-22T20:29:46+08:00 | crates 0、Cargo 0、dist/linux 0；scripts 仅 verify-readiness；dist/windows 3；CI 2；docs/status | **适用 C 代码树**：crates/Cargo/Cargo.lock 子树与 blob 相同（`09c077b0…`/`4f961616…`/`18015eac…`）；M-01 数值对应 C 测试代码 | 非 C 提交重生成；commit 字段仍 34ce4f98（drift 保留）；CI/release.yml、Windows 脚本、manifest 不同不影响 Rust 测试数值；**不** attest 根 tree/CI/manifest |
| **EV-REALBENCH-DEBUG** | `docs/l9.5/real-bench-report.json` | `34ce4f98` / 20:33:32 | 同上 | **适用 C 代码树**（同上）；bench 依赖 crates/构建/Cargo | 非 C 重生成；host 记录为同一机器；commit 绑定 drift 保留；不 attest 环境重跑 |
| **EV-REALBENCH-RELEASE** | `docs/l9.5/real-bench-report-release.json` | `34ce4f98` / 20:33:53 | 同上 | **适用 C 代码树**（同上） | 同上 |
| **EV-ELF-REPRO** | `docs/l9.5/linux-elf-repro.json` | `f4b61818` / 20:45:02 | crates 0、Cargo 0、dist/linux 0；scripts 仅 verify-readiness（**repro 脚本未变**）；CI/release.yml 2 不同 | **适用 C 代码树/构建输入**：crates + Cargo.toml/lock + dist/linux + rust-toolchain/.cargo（未跟踪）与 C 相同 → 两次 clean rebuild 同哈希的可复现性输入未变 | **未在 C 上重跑 bit-identical rebuild**；`.github/workflows/release.yml` 与 CI 在证据后变化（F-05 hook a2443e97 等）→ 构建流水线不同；commit 仍 f4b61818；不 attest “C 上重建结果” |
| **EV-COUNTS** | `docs/l9.5/evidence-counts.json`（**当前已变**） | **C 适用快照**：`34ce4f98`/`f2cc0638`（`f2cc0638` 为 post-C docs 提交，crates 同 C）→ tests 1753 / ignored 6 / cargo_passed 1747 / gate_expected 1749（= C 门 1749+6 口径） | 旧快照：crates 0；当前工作树：**post-C B5**（`bed8fdb6` 等，crates 已变） | **仅旧快照（34ce4f98/f2cc0638）适用 C 代码树**：C 测试 1749 passed + 6 ignored；**当前文件为 post-C（1756 tests / 1750 passed / gate_expected 1752；HEAD 1755/1749）→ 不入 C** | p11 快照用 `f2cc0638`（22:35，1749）；主线 23:14 更新为 post-C（B5）；**不得把 post-C 计数记入 C（IR-23）**；EV 需 C-bound 快照或 Lead/independent 接受旧快照 attestation；当前 EV 状态 STALE（非 tree-equiv） |
| **EV-MANIFEST** | `status/manifest.json` | manifest.commit=`34ce4f98`；**C 树内** updated_at 21:15:15、tests=1749 | status/manifest.json 在 34ce4f98..C 中被改；当前工作树 23:14:49 更新为 tests=1752（post-C，commit 仍 34ce4f98） | **不适用 tree-equiv（不覆盖）**：manifest 自身元数据变化；仅可确认 **C 树内 tests=1749 与 C 门一致**（数值），commit 字段/report 指针已漂移 | **REL-06/GL11D-06 DEFECT 保持**；manifest 属主线/Lead；需主线对齐或独立判断；不用 tree-equiv 替 manifest 背书 |
| **EV-H2-NIGHTLY** | **新批** `docs/l9.5/h2-nightly-2026-12-22.json`（在 C 树内；旧 `h2-nightly-2026-12-20.json` 保留） | date 2026-12-22（round B4-R8/40；30 cases、seed_base=2026122201；2/2 passed；total 650.0s；exit 0；20:45:32–20:56:22） | 非 commit 绑定（文件在 C 树）；非 tree-equiv 论证 | **C 时代批次（在 C 树内）**：date=2026-12-22 ≥ HEAD 日期 → EV 分类 OK；不是 tree-equiv；旧 12-20 批被新批替代 | 不把“新批”说成 tree-equiv；EV 脚本已改为取最新 `h2-nightly-*.json`；若 independent 要求 commit 绑定，H2 文件无 commit 字段，需按文件在 C 树内 attest |
| **EV-H3-OVERNIGHT** | 无 | — | — | **NO ATTESTATION**：`-Hours 8` 过夜 8h 未跑（无文件/无日期） | **保持 MISSING/OPEN/time**；不伪造 8h；夜间窗口/主线；不纳入 att’n |
| **EV-SBOM-LICENSE** | `verify-sbom-license-audit-b1d569b8-2026-12-22.*` | 绑定 C（verify 审计） | — | **C 状态**：Windows full/portable SBOM=`LicenseRef-MITNC-1.0`；LICENSE=MITNC（Windows+Linux tar/deb 5,245B）；**Linux tar/deb 无 SBOM**；rpm/Inno 内部未本地读（CI+provenance 间接）；EV-SBOM-LICENSE 在 C=OK-with-limitation（F-01 仍 OPEN） | **C+1 状态**：repair task-20（post-C；Linux tar/deb 加 SBOM/LICENSE；HEAD `fbc73002` 记已完成/TEMP+WSL 验证、待门后提交；**C+1 未创建**，Lead 决定）→ 若 C+1 成立：新 Linux 资产须重新只读审计（manifest/SBOM/LICENSE）+ 新 release/EV 绑定；**C 固定 b1d569b8，不静默改**；C 与 C+1 分开记录；F-01 仍不提前关 |

## 3. 特别说明

- **EV-COUNTS 的 C 值**：C 门/证据口径 = **1749 passed + 6 ignored**（`tests=1753`、`cargo_passed=1747`、`gate_expected=1749`、`explicit_ignored_reruns=2`；34ce4f98/f2cc0638）。主线 B5-R2/R3 后（8367cf96→bed8fdb6）测试变为 1750/1751；工作树 evidence-counts 23:14 更新为 1756/1750 → **post-C**。任何“C=1750/1756”写法错误（IR-23）。
- **EV-MANIFEST**：C 树内 manifest `commit=34ce4f98`、`tests=1749`、`updated_at=21:15:15` → **C 自身即存在 manifest.commit 漂移**（REL-06/GL11D-06 在 C 上已成立）；tree-equiv 仅说明“测试数值 1749 對應 C 代码树”，不消除 manifest 元数据漂移。
- **H2**：新批在 C 树内（`h2-nightly-2026-12-22.json`）；旧批 `h2-nightly-2026-12-20.json` 仍存在；EV p11 仍指旧批（STALE）；本 attestation 建议按新批与 C 树关系处理，是否接受归 independent/Lead；EV 脚本已更新取最新批。
- **EV-ARTIFACTS / EV-VERIFY-AUDIT / EV-LINUX-AUDIT**：已在 p11 绑定 C（C 9 项审计、readiness canonical 对齐 C、C worktree 重跑 linux-host-audit `git_head=b1d569b8`），不在本 attestation 范围。
- **B5 不入 C**：B5-R1 `8e24c6b7`、B5-R2 `8367cf96`（tests 1749→1750）、B5-R3 `bed8fdb6`（1750→1751；门 1751/0/6/146/753.2s）及后续均 post-C；C 的 9 项归档 `Man大文件\candidate-C-b1d569b8` 为 F-03/F-04 固定集；**dev-latest 可能被 post-C release 覆盖，不以移动后的 dev-latest 当 C**。

## 4. 可复核命令（只读）

```
git rev-parse b1d569b8^{tree} 34ce4f98^{tree} f4b61818^{tree}
git rev-parse b1d569b8:crates 34ce4f98:crates f4b61818:crates
git diff --name-only 34ce4f98..b1d569b8 | sort   # 51 文件
git diff --name-only f4b61818..b1d569b8 | sort   # 同一组 51 文件
git diff --name-only 34ce4f98..b1d569b8 -- crates Cargo.toml Cargo.lock targets dist/linux scripts .github # 期望：scripts/verify-release-readiness.ps1 + CI 2 文件；无 crates/Cargo/dist-linux
git show b1d569b8:status/manifest.json   # commit=34ce4f98/tests=1749
git show 34ce4f98:docs/l9.5/evidence-counts.json   # 1753/6/1747/1749（C 口径）
```

## 6. Lead 决策（23:5x，记录；attestation 待 independent 复核）

- **接受逐项 tree-equiv**：EV-CONFORMANCE / EV-REALBENCH-DEBUG / EV-REALBENCH-RELEASE / EV-ELF-REPRO 适用 C 代码树（crates/Cargo.toml/Cargo.lock/dist-linux 相同）；**待 independent 复核**；非泛化。
- **EV-COUNTS**：**C 口径固定 = 1749 passed / 0 failed / 6 ignored / 146 rows**（旧快照 34ce4f98/f2cc0638）；**保持旧快照 attestation（不做 tree-equiv）**；post-C counts（bed8fdb6/HEAD）**不得入 C**（IR-23）。
- **EV-MANIFEST**：**不覆盖 → OPEN**（C 树 manifest.commit=34ce4f98/1749 与 C 不一致；REL-06/GL11D-06 仍 DEFECT）；C+1 范围加入 **manifest/EV/counts 对齐 C+1**（C+1 counts 实测于 C+1，不抄 1749 或 B5 1751/1752）。
- **EV-H2-NIGHTLY**：新批（`h2-nightly-2026-12-22.json`，C 树内）OK；非 tree-equiv。
- **EV-H3-OVERNIGHT**：missing 保持 OPEN/time。
- **EV-SBOM-LICENSE**：C = OK-with-limitation（Windows SBOM MITNC；Linux tar/deb LICENSE MITNC、无 SBOM；**rpm 载荷现已本地读（WSL rpm 6.0.1；非 clean）：manifest commit=C/llvm 23.1.7、LICENSE MITNC、`rpm -qpl` 28 路径、**无 `sbom.spdx.json`**、payload `--version`=C+LLVM 23.1.7、doctor 0/0**；Inno 内部仍未读；见 `verify-f02-rpm-payload-wsl-2026-12-22.*`）；C+1 由 repair 481 + Lead 决定后复审（C+1 rpm 应含 SBOM，用 WSL `rpm --root`+`rpm -qpl`/`%{LICENSE}` 复审）。
- **F-01/F-03/F-04 保持 OPEN**；C 固定 `b1d569b8`/归档不变；post-C 不入 C；**post-C release `51097922868`（head 47ae162e = B5-R4+repair 481）仅作 post-C 实验审阅，不记入 C/C+1**。

## 5. 边界（不写通过）

只读 Git attestation；未重生成/未改主线证据、manifest、CI、核心、dist、归档；未跑 cargo/构建/QEMU（VM 见 F-04 独立证据）；接受与否归 independent/Lead；**不**宣告 EV 全清、F-01/F-03/F-04/F-05 关闭、Gate-L/Linux full/1.0/发布通过；C 固定 b1d569b8；H3-overnight 保持 OPEN；C+1 待 Lead 决定与 repair task-20；post-C（B5）不混入 C。
