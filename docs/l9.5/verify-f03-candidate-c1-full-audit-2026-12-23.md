# 候选 C+1（release 标识 `6881e9a3`；源 `1f0e715c`）全 9 项只读审计（V-481-1/2/3；F-03/F-01/IR-22；**C 与 C+1 分开、不回填 C**）

> 角色：并行 AI-2 `verify-release`（task-14）。Lead 指令（晨间）：C+1 = `b1d569b8`(C) + `1f0e715c`(F，repair 481 仅 `dist/linux` 10 文件) + `6881e9a3`(E，manifest/EV/counts/docs 3 文件)；**C+1 候选/发布标识=E、源/打包=F**；用户 dispatch 的 C+1 release **`51212950776`**（candidate-c1 @E）成功后按 P5 §19.2 V-481-1/2/3 全 9 项复审；证据提交 **main**（不动 `candidate-c1`/E；锁空时；只 add 自己范围）；C 固定/归档不动；B5-R1–R20 不入 C+1；不写通过；F-01/F-03/F-04/IR-22/F-02 保持 OPEN；完成后暂停（用户 09:00 指示：中午再开始）。
> 证据：本文件 + `verify-f03-candidate-c1-full-audit-2026-12-23.json` + `verify-f03-candidate-c1-strict-2026-12-23.json`（`install-verify-artifacts -Strict -AuditLinuxInternals`）+ `verify-f03-candidate-c1-audit-packages-2026-12-23.json`（`dist/linux/audit-packages.py` tar/deb 内部）+ `verify-f03-candidate-c1-rpm-wsl-raw-2026-12-23.txt`（WSL rpm 6.0.1 载荷审计）+ `verify-candidate-c1-release-2026-12-23.json`（release 51212950776）+ `verify-candidate-c1-ci-2026-12-23.json`（CI 51203987608）+ `verify-candidate-c1-integrity-2026-12-23.json` + `verify-sbom-license-audit-6881e9a3-2026-12-23.{md,json}`。归档（不入库）：`Man大文件\candidate-c1-6881e9a3`（9 项 + `ARCHIVE-SHA256.json` + `ARCHIVE-README.md` + 日志）、干净审计目录 `Man大文件\candidate-c1-6881e9a3-audit`（9 项）。

## 1. 身份与绑定（E / F / C；**不是 C**）

- **C**（固定）= `b1d569b8`；C 归档 `Man大文件\candidate-C-b1d569b8` 不动；C 的 9 项/CI/release 原样保留；**C 的 Linux tar/deb/rpm 无 SBOM 限制保留、不回填 C+1**。
- **F**（源/打包 commit）= `1f0e715c` = C + repair 481（`dist/linux` 10 文件：package_meta/make-sbom/audit-packages/sbom-smoke/smokes/package-full/make-deb/make-rpm）；无 crates/Cargo/CI/check.ps1/B5。
- **E**（C+1 候选/发布标识）= `6881e9a3` = F + 3 文件（`docs/l9.5/candidate-c1-gate-2026-12-23.md`、`docs/l9.5/evidence-counts.json`、`status/manifest.json`）；**E 固定**（release 从 E 构建；不动 candidate-c1）。
- **release**：**`51212950776`**（workflow_dispatch；branch candidate-c1；head **E**；**completed/success** 01:17:24Z；jobs：`linux-full (ubuntu)` success、`windows-full (windows)` success；FIFO 排在 B5-R21 dispatch release `51212903296` 之后、不取消）。
- **资产 commit**：release `MAN_COMMIT=$GITHUB_SHA`=**E** → 包内 manifest/lanc `--version`/SBOM/provenance **commit=E**；**repo** `status/manifest.json`/`evidence-counts.json` **commit=F**（源 commit 约定；自引用限制）→ **源 F/标识 E**；`REL-06/GL11D-06` 按该口径待 independent task-21 复核/关闭。
- **C+1 计数（实测于 C+1 source tree）**：本地门 2026-12-23 07:47:39–08:01:21（~822s）`QUALITY GATE PASSED / exit 0`：**1749 passed / 0 failed / 6 ignored**（tests 1753/ignored 6/cargo-passed 1747/gate_expected 1749/reruns 2；bins 129；QEMU boot smoke PASS；未单列 QEMU 8/8，不宣称）；**不抄 C 1749 或 B5 1766**。`counts@E` commit=F、totals 1753/6/1747/1749/2；`manifest@E` commit=F、tests=1749、candidate_c=C+1（source F/base C）。
- **C+1 CI**：run **`51203987608`**（candidate-c1 push @E；completed/success；四 job 全 success：linux-full/ubuntu-latest/ubuntu-24.04-arm/windows-latest）；**linux-full check-run notice：`LINUX-FULL AUDIT: passed=1636 failed=0 ignored=6 rows=144 failed_lines=0 skip_lines=0`**（与 C 第 8 跑口径一致）；windows annotation `doctor: 0 errors, 0 warnings`；匿名日志 403（job/step/check/notice 为直接可得证据；C+1 CI 用 candidate-c1 分支 ci.yml，无 B5 CI 改动）。
- **post-C 实验** `51097922868`（47ae162e=B5-R4+repair 481）仅作为 repair 481 真实构建的旁证**引用**；**不入 C/C+1**。

## 2. 9 项一致集（archive `candidate-c1-6881e9a3`；与 provenance/sums 全部一致）

| 资产 | bytes | sha256 |
|---|---|---|
| `man-lang_0.1.0_amd64.deb` | 172,850,064 | `69a60e1f…` |
| `man-lang-0.1.0-1.x86_64.rpm` | 129,311,768 | `c72a9f2d…` |
| `man-lang-0.1.0-linux-x86_64-full.tar.gz` | 174,038,103 | `05971f24…` |
| `man-lang-0.1.0-x86_64-pc-windows-msvc-full.zip` | 153,457,026 | `cc9a3e62…` |
| `man-lang-0.1.0-x86_64-pc-windows-msvc-portable.zip` | 1,839,479 | `aebc2a56…` |
| `ManLang-Setup-0.1.0-x64.exe` | 89,779,007 | `37c8137e…` |
| `SHA256SUMS` | 514 | `a04457ee…` |
| `SHA256SUMS-linux` | 291 | `0a276475…` |
| `release-provenance.json` | 6,213 | sha256 `50182398844da53219494703c49aa329fb3953f7e416053434c39e2010376a69`；IR-25 更正：原写 6,205B 为笔误（C 值），实测 6,213B/`50182398…`（JSON/archive/integrity 原已正确） |

完整 64 位 sha 见 JSON/`ARCHIVE-SHA256.json`；9 项 hash 与 provenance assets/sha256sums 全对；`sums_ok=true`；`unlisted_in_sums=[]`；provenance：commit.short=E/full 同；`ci.run_id=51212950776`；generated_at 2026-12-23T01:17:17Z；**is_signed=false、is_release=false**；audit findings=0/verdict OK/expect=E。

## 3. 审计结果（全 9 项 Strict + 内部）

- **`install-verify-artifacts -Strict -AuditLinuxInternals -ExpectCommit 6881e9a3`**（`verify-f03-candidate-c1-strict-2026-12-23.json`）：**verdict OK；findings 0；exit 0**；expect=E；两 sums 全部匹配（SHA256SUMS 5 行 + SHA256SUMS-linux 3 行）；unlisted 仅 `release-provenance.json`（非 finding）；`linux_internals` exit=0/verdict OK/findings 0/limits=[rpm payload not locally read on Windows]；PE/zip/tar/deb/rpm 魔数与 hash 正常。
- **`audit-packages.py`**（`verify-f03-candidate-c1-audit-packages-2026-12-23.json`）：**verdict OK；findings 0；expect=E**；sums-linux 3 行 audited/match；limits=[rpm payload not locally read on Windows]；
  - **tar.gz**：findings 0；manifest commit=**E**/llvm 23.1.7/version 0.1.0/kind portable-tar-full；**n_declared=15、n_payload=15、n_sbom_files=14**；`sbom.spdx.json` 9,762B sha `ab5c8b99…`：SPDX-2.3、CC0-1.0、name `man-lang-0.1.0-linux-x86_64-portable`、creators `Tool: dist/linux/make-sbom.py`、`licenseConcluded/licenseDeclared=LicenseRef-MITNC-1.0`、comment `host=linux-x86_64 commit=6881e9a3… llvm=23.1.7`、n_files=14、n_relationships=15；LICENSE 5,165B sha `9d9ca130…`；payload_files=16。
  - **deb**：findings 0；同 manifest/SBOM；`sbom.spdx.json` 两路径 `/usr/lib/man-lang/` + `/usr/share/man-lang/`（一致）；LICENSE 同；payload_files=21。
  - **rpm**：audit-packages Windows 侧 limitation → **WSL 补**（§4）。
- **Windows zip 内部**（只读）：full zip 449 entries、manifest commit=E/kind portable-zip-full/files=448（含 sbom）、LICENSE MITNC（含 NO CLAUDE）、SBOM SPDX-2.3/LicenseRef-MITNC/447 files/creators dist/sbom.ps1、含 LLVM、无 android/JNI；portable 7 entries、manifest commit=E/files=6、SBOM 5 files、无 LLVM；**Inno 内部未读**（F-06/IR-22 限制；release windows-full job acceptance + CI smoke 间接）。

## 4. WSL rpm 载荷审计（`scripts/verify-linux-rpm-wsl.sh <rpm> 6881e9a3`；**无 allow**；WSL Ubuntu 26.04.1 + rpm 6.0.1；非 clean OS）

- **SUMMARY：pass=23 / fail=0 / skip=0**（`verify-f03-candidate-c1-rpm-wsl-raw-2026-12-23.txt`；raw 中 PASS: 行数 31 含重复捕获，以脚本 SUMMARY 为准）。
- `rpm -qpl` **30 路径**（C 28 + 2 SBOM 路径 `/usr/lib/man-lang/sbom.spdx.json`、`/usr/share/man-lang/sbom.spdx.json`）；`%{LICENSE}=LicenseRef-MITNC-1.0`；`rpm --root -i` rc=0；payload `--version`=**commit 6881e9a3 + LLVM 23.1.7**；`doctor` **0 errors, 0 warnings**；LICENSE MITNC（含 NO CLAUDE）；manifest commit=E/llvm 23.1.7/version 0.1.0/files=15（列 sbom）；**SBOM 两路径一致、SPDX-2.3/LicenseRef-MITNC/14 文件、逐文件 sha256/bytes 14/14 一致**；`rpm --root -q` man-lang-0.1.0-1.x86_64、`-e` rc=0 零残留。
- 对照：C rpm（`--allow-no-sbom`）23 PASS、28 路径、无 SBOM → **C+1 rpm 修复 481 生效**。

## 5. manifest / counts / EV 对齐（源 F / 标识 E；待 independent）

- repo `manifest@E`：commit=**F**/tests=**1749**/candidate_c=C+1（base C/source F/b5_excluded）；repo `counts@E`：commit=**F**、totals **1753/6/1747/1749/2**（C+1 实测）；**资产** manifest/lanc/SBOM/provenance commit=**E**；E=F+3（manifest/EV/counts/docs）；F=C+dist/linux 10；crates/Cargo/CI/check.ps1 全同 C。
- EV（`verify-candidate-c1-evidence-regen-plan-2026-12-23-p13.json`）：见 §7；readiness（`verify-release-readiness-2026-12-23-c1.json`）：见 §7。
- **REL-06 / GL11D-06**：按「源 F/标识 E」口径对齐；CONFORMANCE/REALBENCH×2/ELF 为 **tree-equiv**（证据 commit 34ce4f98/f4b61818；crates/Cargo/dist-linux 同 C/F/E；未在 C+1 重生成）；**待 independent task-21 复核**（接受树等价或要求 C+1 重生成）。

## 6. F 状态 / 关闭建议（verify 不自行关闭）

- **F-01**：C+1 真实包 **SBOM/许可齐全**：Windows full/portable SBOM=LicenseRef-MITNC-1.0+LICENSE MITNC；Linux **tar/deb/rpm 均含 sbom.spdx.json**（SPDX-2.3/LicenseRef-MITNC/14 文件逐一匹配）+LICENSE MITNC；rpm `%{LICENSE}`=MITNC。**关闭建议**：independent task-21 复核 + Lead/用户签核可关 F-01，如实注明「**C 冻结无 SBOM 限制保留、不回填 C+1**；**Inno 内部未读**；审计 self-consistency」；verify 不自行关闭。**保持 OPEN**。
- **F-03**：**OPEN**（C+1 全 9 项审计/CI/Linux full/EV/readiness 已就绪；仍需 F-04 Windows 交互/UAC、C+1 clean VM、Fedora/RHEL、arm64、物理 + independent/Lead + IR-22 接受）。
- **F-04**：**OPEN**（C clean Linux VM 41 PASS/12 FAIL（环境1+工具11；0 产品缺陷）+ C+1 GHA/release Linux 验收；Windows 交互/UAC 由 Lead/用户；C+1 clean VM/Fedora-RHEL/arm64/物理待）。**F-02 余项**：rpm `--root`/payload（WSL）/clean VM rpm--root 已验；clean VM payload 直接运行受限；断电/磁盘满等未做。**IR-22**：OPEN（Linux SBOM 已落位；Inno 内部/rpm 本地限制如实；independent 复核）。
- **H3-overnight**：missing/OPEN（不伪造 8h）；H2 单批（C 时代 12-22 批；相对源 F/树；非 tree-equiv）；C+1 位 `counts` 实测、`manifest` 源 F。

## 7. C+1 EV / readiness（本次提交）

- **EV p13**（`verify-candidate-c1-evidence-regen-plan-2026-12-23-p13.json`；candidate=E、source=F）：**ok 9**（H3-SOAK-1/2、H2-NIGHTLY、COUNTS、MANIFEST、ARTIFACTS、SBOM-LICENSE、VERIFY-AUDIT、LINUX-AUDIT）、**stale 4**（CONFORMANCE、REALBENCH-DEBUG/RELEASE、ELF-REPRO；tree-equiv）、**missing 1**（EV-H3-OVERNIGHT）、**drift 4**（上述 4 项证据 commit 仍 34ce4f98/f4b61818）；tree_equiv 4；H2/H3 12-22 批按 F^=C 日期 12-22 判 OK；COUNTS/MANIFEST=源 F；C+1 证据已覆盖 ARTIFACTS/SBOM/VERIFY/LINUX；H3-overnight OPEN。
- **readiness C+1**（`verify-release-readiness-2026-12-23-c1.json`；C p18 基线 + C+1 delta；31 checks）：**EVIDENCE_PRESENT 4**（REL-01、REL-02、REL-06、GL11D-07）、**PARTIAL 21**、**MISSING 1**（REL-07）、**ENV_BLOCKED 4**、**BLOCKED 1**、**DEFECT 0**；REL-06 源 F/标识 E（待 independent）；GL11D-06→PARTIAL（tree-equiv）；REL-04→PARTIAL（C clean VM+夹具；C+1 clean VM 未跑）；GL10-S4/GL11D-08 仍 PARTIAL；GL11D-01/02/03/REL-05 ENV_BLOCKED；GL11D-04 BLOCKED；**release_gate_ready=false；Gate-L NOT_PASSED；1.0 未完成；无发布**；F-01/F-03/F-04/IR-22/F-02 OPEN。
- C p18/C 证据 **原样保留**，C 与 C+1 分开、不回填 C。

## 8. 边界

只读审计 + WSL/归档（`Man大文件` 不入库）；未改 C/归档/candidate-c1/E/CI/核心/dist；未改主线证据/manifest；无管理员/UAC/提权；WSL 非 clean OS；VM 均标 VM；审计为 self-consistency（非构建来源/签名/clean-VM）；Inno 内部未读；rpm 由 WSL 非 clean OS 补；C+1 未冻结发布；不写通过；不宣告 Gate-L/Linux full/1.0/发布/真机/clean-VM 通过；B5 不入 C+1；post-C 实验仅引用；independent task-21 待（中午恢复）。
