# 候选 C+2（release 标识 `be292d70`；源/打包 `dee27428`；base C+1 `6881e9a3`）全 9 项只读复审（V-481 + IR-26/IR-27 修复；**C+2 候选、未冻结收口；不写 release-ready/F-04 通过**）

> 角色：并行 AI-2 `verify-release`（task-14）。Lead 指示：C+2 = C+1 E（`6881e9a3`，缺陷候选保留）+ repair 482/483（`dist/package.ps1` 显式 debug→um 454 + requiredLibs；`dist/windows/clean-sdk-link-smoke.ps1 -RequireAll28`；docs/l7）+ E2（`be292d70`：gate/counts/manifest）；源/打包 **F2b=`dee27428`**；候选/发布标识 **E2=`be292d70`**；release **`51250121568`**；用户 dispatch；Lead 做 clean Win11 C+2 复测；verify 做 9 项/Strict/audit-packages/WSL rpm/clean-SDK/smoke/档案/EV/readiness C+2 并复审 clean Win11 证据；C+1/C 归档不动；B5 不入 C+2；不写 C+2 release-ready/F-04 通过；F-03/F-04 待 P8。
> 证据：本文件 + `verify-f03-candidate-c2-full-audit-2026-12-23.json` + `verify-f03-candidate-c2-strict-2026-12-23.json` + `verify-f03-candidate-c2-audit-packages-2026-12-23.json` + `verify-f03-candidate-c2-rpm-wsl-raw-2026-12-23.txt` + `verify-candidate-c2-{release,ci,integrity}-2026-12-23.json` + `verify-f04-windows-clean-sdk-{c2-inventory,c2,repair-smoke-c2,fix482,c1-fail}-2026-12-23.json` + `verify-f04-windows-clean-vm-c2-raw-2026-12-23.txt`（Lead raw）+ Lead `f04-windows-clean-vm-c2-2026-12-23.md`（main `3b0b94e2`）+ `verify-sbom-license-audit-be292d70-2026-12-23.{md,json}` + `verify-linux-host-audit-c2-be292d70-2026-12-23.json` + EV `verify-candidate-c2-evidence-regen-plan-2026-12-23-p14.json` + readiness `verify-release-readiness-2026-12-23-c2.{json,md}`。归档（不入库）：`Man大文件\candidate-c2-be292d70`（9 项 + ARCHIVE-SHA256/README + 日志）+ `candidate-c2-be292d70-audit`（9 项）。

## 1. 身份/范围（C 与 C+1 与 C+2 分开）

- **C+2 = C+1 E（`6881e9a3`）+ F2（`849fe8df`：repair 482）+ F2b（`dee27428`：repair 483 `-RequireAll28` + docs）+ E2（`be292d70`：gate/counts/manifest 3）**；**源/打包=F2b；候选/发布标识=E2**；`E1..E2` diff = **6 文件**：`dist/package.ps1`、`dist/windows/clean-sdk-link-smoke.ps1`、`docs/l7/release-clean-sdk-link-smoke.md`、`docs/l9.5/candidate-c2-gate-2026-12-23.md`、`docs/l9.5/evidence-counts.json`、`status/manifest.json`；**无 `crates/`、`Cargo.*`、`.github/`、`scripts/check.ps1`、`dist/linux` 差异**；crates/Cargo/dist-linux 同 C+1/C；B5 代表 commit 非 C+2 祖先；C/C+1 归档不动；不回填。
- **release**：**`51250121568`**（workflow_dispatch；candidate-c2；head E2；**completed/success**；dev-latest updated 04:59:20Z；provenance commit=E2、run=51250121568、generated 2026-12-23T04:59:18Z、sums_ok=true、unlisted=[]、audit findings=0、is_signed=false、is_release=false；jobs linux-full + windows-full（Lead 确认；API 匿名 rate limit 12:54–13:46 → jobs/run 明细待回填））。
- **计数（C+2 实测；attempt2）**：本地门 12:28:45–12:45:04（~979s）PASS：**1749 passed / 0 failed / 6 ignored**（tests 1753/ignored 6/cargo-passed 1747/gate_expected 1749/reruns 2；QEMU boot smoke PASS；未单列 QEMU 8/8）；**attempt1（12:19:41–12:27:28）失败**：唯一失败 `no_alloc_rejects_indirect_calls`（单测；单独重跑通过；疑似并行负载 flake；如实记录）；`manifest@E2` commit=**F2b**/tests=1749/candidate C+2；`counts@E2` commit=**F2b**/totals 1753/6/1747/1749/2；资产在 E2 构建（commit=E2）。
- **C+2 CI**：candidate-c2 分支 ci.yml（无 B5 CI 改动）：F2 run `51244156779` success（四 job；linux audit **passed=1636 failed=0 ignored=6 rows=144 failed_lines=0 skip_lines=0**；windows doctor 0/0）；F2b run `51247221910` success（四 job；同 audit）；E2 run `51249876607` 快照时 in_progress（ubuntu/arm success；linux-full/windows 待完成；API rate limit 13:46 后回填）。
- **C+1 缺陷（IR-26/IR-27）**：C/C+1 full/Inno 缺 `uuid.lib` + 28 个 `d.lib` 结尾 SDK lib（`package.ps1 -notmatch 'd\.lib$'` 大小写不敏感）；C+1 clean Win11 `lanc build hello` FAIL；CI/clean-PATH 未捕获（CI Smoke 用 workspace lanc+系统 clang；release clean-PATH 在带 VS/SDK runner 上）；C+1 非 release-ready（归档保留）。

## 2. 9 项一致集（archive `candidate-c2-be292d70`；sha=provenance=sums 全对）

| 资产 | bytes | sha256 |
|---|---|---|
| `man-lang_0.1.0_amd64.deb` | 172,850,022 | `a1bf8ec8…` |
| `man-lang-0.1.0-1.x86_64.rpm` | 129,311,749 | `d57859f5…` |
| `man-lang-0.1.0-linux-x86_64-full.tar.gz` | 174,039,594 | `b5d58f0d…` |
| `man-lang-0.1.0-x86_64-pc-windows-msvc-full.zip` | 157,188,490 | `2bf9c95a…` |
| `man-lang-0.1.0-x86_64-pc-windows-msvc-portable.zip` | 1,839,481 | `a40e4a18…` |
| `ManLang-Setup-0.1.0-x64.exe` | 91,259,524 | `faef1cec…` |
| `SHA256SUMS` / `SHA256SUMS-linux` | 514 / 291 | `88ff6f05…` / `0a6015ac…` |
| `release-provenance.json` | （见 JSON） | `9dd0bf98…`（commit=E2/run=51250121568） |

完整 64 位 sha 见 JSON/`ARCHIVE-SHA256.json`；9 项 hash 与 provenance/sums 全对；`C2_DOWNLOAD_DONE`；归档含 ARCHIVE-SHA256/README/日志；`Man大文件\candidate-c2-be292d70-audit`（9 项干净审计目录）。

## 3. 审计（全 9 项 Strict + 内部）

- **`install-verify-artifacts -Strict -AuditLinuxInternals -ExpectCommit be292d70`**：**verdict OK；findings 0；exit 0**；sums 全匹配；unlisted 仅 `release-provenance.json`；`linux_internals` exit=0/verdict OK/findings 0/limits=[rpm payload not locally read on Windows]（`verify-f03-candidate-c2-strict-2026-12-23.json`）。
- **`audit-packages.py`**：**verdict OK；findings 0；expect=E2**；tar/deb：manifest commit=**E2**、llvm 23.1.7、files=15、n_declared=15/n_payload=15、**n_sbom_files=14**；`sbom.spdx.json` sha **`e10b3883…`**（SPDX-2.3/LicenseRef-MITNC/14 files/15 rels；created 2026-12-23T04:48:49Z）；LICENSE 5,165B `9d9ca130…`；rpm limitation → WSL 补（`verify-f03-candidate-c2-audit-packages-2026-12-23.json`）。
- **WSL rpm 6.0.1（非 clean OS；无 allow）**：**23 PASS / 0 FAIL / 0 SKIP**（raw 31 PASS 行含重复；以 SUMMARY 为准）：`rpm -qpl` 30 路径（含两 SBOM 路径）、`%{LICENSE}`=LicenseRef-MITNC-1.0、payload `--version`=**E2+LLVM 23.1.7**、doctor **0/0**、SBOM 两路径一致/14 文件哈希全对、`rpm --root -q/-e` 零残留（`verify-f03-candidate-c2-rpm-wsl-raw-2026-12-23.txt`）。
- **Windows full/portable zip 内部**：full entries **477**、libs **464**（um **454** / ucrt 6 / msvc 3 / clang 1）、**uuid=9**（`Uuid.Lib`/`mfuuid.lib`/`gpmuuid.lib`/`mbnapi_uuid.lib`/`vds_uuid.lib`/`vss_uuid.lib`/`wbemuuid.lib`/`wmcodecdspuuid.lib`/`wsbapp_uuid.Lib`）、manifest commit=E2/kind portable-zip-full/files=476、SBOM SPDX-2.3/LicenseRef-MITNC/**475 files**、LICENSE MITNC、含 LLVM、无 android/JNI；portable entries 7、manifest commit=E2、SBOM 5 files、无 LLVM；**Inno 内部未直接读**（限制；clean Win11 + repair smoke `-WithInstaller` 安装树 28/28 覆盖）。

## 4. IR-26/IR-27 修复验证（Windows uuid.lib / 28 libs；clean-SDK）

- **clean-SDK inventory `-RequireAll28`**（verify 脚本；C+2 full zip）：**PASS**——entries 477、libs 464、**um 454**、ucrt 6/msvc 3/clang 1、**uuid=9**、**28/28**、required 0 missing；manifest commit=E2/llvm 23.1.7/crt bundled（`verify-f04-windows-clean-sdk-c2-inventory-2026-12-23.json`）。
- **clean-SDK `-RunHello -RequireAll28 -RequireCleanSdk`（宿主 env 代理**：LIB/INCLUDE/VC*/WindowsSdk* 置 `C:\__no_sdk__`、PATH 仅 System32/Windows；非 clean VM）：**PASS**——`lanc new/--check/build/run hello`（hello.exe 构建并运行）（`verify-f04-windows-clean-sdk-c2-2026-12-23.json`）。
- **repair smoke C+2 full+Inno（`dist/windows/clean-sdk-link-smoke.ps1 -WithInstaller -RequireAll28 -ExpectCommit be292d70`；宿主 env 代理）**：**56 PASS / 0 FAIL**——Inno 静默安装树 28/28 在、um 454、E2+LLVM、doctor 0/0、new/--check/build/hello 运行、卸载 exit0 零残留、PATH 恢复（`verify-f04-windows-clean-sdk-repair-smoke-c2-2026-12-23.json`）。
- **F2P（同一 verify 脚本）**：C+1 full `cc9a3e62…` inventory **FAIL**（um 426<454；required 8 missing；28/28 missing）且 `-RunHello` **FAIL**（clang 失败；uuid.lib 缺失）（`verify-f04-windows-clean-sdk-c1-fail-2026-12-23.json`）；fix-482 重建 full `c4582a3d…` inventory+hello **PASS**（`verify-f04-windows-clean-sdk-fix482-2026-12-23.json`）；repair F2P 旧 C+1 FAIL 14/24 → 修复 PASS 56。
- **clean Win11 正式复测（Lead；C+2 E2 资产；离线；VM `Man-F04-Win11-BIOS`；Win11 LTSC Eval 26100；已清 C+1 残留）**：**PASS**——full/Inno `--version`=E2+LLVM 23.1.7、doctor **0/0**、new/--check/build exit0、`hello.exe` 存在且**运行 exit0**；Inno 静默安装 exit0、卸载 exit0、prefix 不存在、**零残留**；portable slim 预期（无 LLVM→doctor exit1）；离线（Ethernet disabled）；无 checkpoint/同一 VM 限制。verify 解析 Lead raw `RESULT` JSON 复核：`full_hello_exit=0`、`inno_hello_exit=0`、`inno_install_exit=0`、`inno_uninstall_exit=0`、`inno_prefix_after=false`、`inno_residue=""`、`offline=disabled`（`verify-f04-windows-clean-vm-c2-raw-2026-12-23.txt`；Lead MD `docs/l9.5/f04-windows-clean-vm-c2-2026-12-23.md`）。

## 5. manifest / counts / EV / readiness（源 F2b / 标识 E2）

- `manifest@E2`：commit=**F2b**/tests=**1749**/candidate C+2（source F2b/base C+1 E）；`counts@E2`：commit=**F2b**/totals 1753/6/1747/1749/2（C+2 实测）；E2=F2b+3（gate/counts/manifest）；F2b=E1+repair 482/483；dist/linux 同 C+1；crates/Cargo/CI 同 C。
- **EV p14**（`verify-candidate-c2-evidence-regen-plan-2026-12-23-p14.json`；candidate=E2、source=F2b、base C=b1d569b8 作 H2/H3 12-22 批日期参考）：**ok 9 / stale 4 / missing 1 / drift 4**；ok=H3-SOAK-1/2、H2-NIGHTLY、LINUX-AUDIT（C+2 重跑 git_head=E2；`verify-linux-host-audit-c2-be292d70-2026-12-23.json`）、COUNTS（源 F2b）、MANIFEST（源 F2b）、ARTIFACTS、SBOM-LICENSE、VERIFY-AUDIT；stale=CONFORMANCE、REALBENCH×2、ELF（tree-equiv：crates/Cargo/dist-linux 同；未在 C+2 重生成）；missing=EV-H3-OVERNIGHT；tree_equiv 6（含 COUNTS/MANIFEST）；drift 4。
- **readiness C+2**（`verify-release-readiness-2026-12-23-c2.{json,md}`；`scripts/verify-c2-readiness.ps1`；C p18 基线+C+2 delta；31 checks）：**EVIDENCE_PRESENT 4（REL-01、REL-02、REL-06、GL11D-07）/ PARTIAL 21 / MISSING 1（REL-07）/ ENV_BLOCKED 4 / BLOCKED 1 / DEFECT 0**；**release_gate_ready=false**；Gate-L NOT_PASSED；1.0 未完成；无发布；C+2 候选未冻结收口。**REL-02** 证据：9 项/Strict/audit/WSL/clean-SDK/inventory/repair smoke/**clean Win11 PASS**；**GL11D-06** PARTIAL（tree-equiv）；**GL11D-08/GL10-S4/REL-04** PARTIAL（F-04 余项）；**REL-06** 元数据一致（P7 收口；F-01 closed）。

## 6. F/IR 状态与关闭意见（verify 不自行关闭；交 independent P8/Lead）

- **IR-26（P1）**：verify 审计**支持关闭建议**——根因修复（`package.ps1` 显式 debug 清单→um 454；28/28 在 full/Inno 安装树）；C+2 full inventory PASS（um 454/libs 464/uuid=9/28/28）；clean Win11 full/Inno `lanc build hello` PASS（Lead）；repair F2P/PASS + verify F2P/PASS；**限制**：Inno 内部未直接读、clean Win11 为 VM、宿主 env 代理非 clean VM；最终由 P8/Lead 定。
- **IR-27（P2）**：根因/CI 未捕获分析**确认**（CI Smoke 用 workspace lanc+系统 clang；release clean-PATH 在带 VS/SDK runner 上；无包内必需库断言）；C+2 增 `dist/windows/clean-sdk-link-smoke.ps1`（`-RequireAll28`）+ `package.ps1` requiredLibs 守卫；**CI workflow 未改**（C+2 无 CI 改动）→ **CI 接入 clean-SDK smoke/inventory 仍为残余建议**（由 Lead/主线定）；P8 复核。
- **F-01**：**CLOSED_BY_REVIEW**（Lead 签核；元数据独立；不受 Windows 缺陷影响；C+2 元数据一致）；不重开。
- **F-03 / F-04**：**保持 OPEN**；C+2 clean Win11 **Windows 基础项 PASS**（full/Inno/portable/离线/安装/卸载/hello）；**余项**：Windows 升级/回滚/持久 clean VM/Inno 内部、**C+2 clean Linux VM**、RHEL/Rocky、arm64、物理/真机、物理 air-gap；EV tree-equiv/H3-overnight/29 FI；F-02 余项/H3/P0 OPEN；**由 independent P8 + Lead 定**；**不写 C+2 release-ready/F-04 通过**。
- **C+1**：缺陷候选（保留不动；非 release-ready；归档 `candidate-c1-6881e9a3` 保留）；C 归档 `candidate-C-b1d569b8` 不动；B5 不入；post-C 实验仅引用。

## 8. P8 / Lead 收口更新（`dcc6f47f` / `8a3d4a39`；verify `33c65cbb` 已验收）

- **independent P8（`dcc6f47f`）**：**IR-26、IR-27、IR-25 → CLOSED_BY_REVIEW**；**新增 IR-28 [P2] OPEN**（C+2 gate attempt1 `no_alloc_rejects_indirect_calls` flake；attempt1 不可隐去；attempt2 1749/0/6 + 单跑独立通过支持 flake 判断但根因未定位；CI/门观察）；**IR-08 → FIXED_AWAITING_REVIEW**（F-03 仍 OPEN）；**IR-06 OPEN**（F-04 余项）；**F-01 保持 CLOSED_BY_REVIEW**；**F-04/F-03/F-02/H3/29 FI/P0 OPEN**；**F-04 不建议此时关闭**（余项：C+2 clean Linux VM、Windows 升级/回滚/持久/Inno 内部、RHEL/Rocky、arm64、物理 ENV_BLOCKED）；C+2 冻结/采用由 Lead/用户定；B5 不入 C+2。
- **Lead 决定（`8a3d4a39`）**：**冻结 C+2 E2=`be292d70`**（源 F2b=`dee27428`；base C+1 E=`6881e9a3`；载体归档 `candidate-c2-be292d70`；C/C+1 保留）；**C+2 非 release-ready/未发布**；**F-04/F-03/F-02/H3/29 FI/P0 保持 OPEN（F-04 严格口径，不书面豁免）**；F-01 closed；IR-26/27/25 closed（P8）；IR-28 open；IR-27 CI 接入 clean-sdk smoke 为后续建议（C+2 后不改 CI）；C+2 clean Linux VM 未跑 → F-04 余项。
- **verify**：`33c65cbb` 已由 Lead 验收（C+2 复审/EV p14/readiness c2）；本文件 §6 的关闭意见（IR-26 支持关闭等）与 P8/Lead 收口一致，以 P8/Lead 为最终口径；**API 回填完成（13:47；匿名 rate limit 13:46:50 重置）**：release `51250121568` completed/success（linux-full 04:47:34–04:54:07 success；windows-full 04:54:11–04:59:25 success；updated 04:59:26Z）；E2 CI `51249876607` completed/success（四 job；linux-full audit **1636/0/6/144/0**；windows doctor 0/0）；E2 check-runs/annotations 已回填至 release/CI/integrity/audit/readiness 证据（13:47 小提交）；C+2 clean Linux VM/Rocky 若完成另报；**不写 C+2 release-ready/F-04 通过**。
- **F-04 Windows 余项（Lead 13:3x；`f04-windows-clean-vm-c2-persist-upgrade-2026-12-23.md`，main `807e1c08`）**：**持久重启 PASS**（C+2 Inno 安装→重启 LastBoot 13:15:08/uptime 6.4min→`--version`=E2+LLVM 23.1.7、doctor 0/0、new/check/build/hello 运行、卸载零残留；初始 persist 脚本 RECONNECT_FAILED 记为脚本 bug）；**真实包升级/回滚 PASS**（fix-482 Inno commit E → C+2 Inno E2 → 回滚 fix-482 E；**同版本 0.1.0，非版本号升级**；doctor 0/0、build/hello、外部用户数据保留、卸载零残留；离线）；**D16 观察**：安装根放 `my-notes.txt` → doctor 1 error E-DOCTOR-MANIFEST（未列入 manifest 额外文件）；外部用户数据 → doctor 0/0；非产品构建缺陷；F-02 smoke 安装根用户文件场景不据此判 doctor 通过（交 P8/Lead 判断是否补文档/测试）；**F-04 余项缩小为**：C+2 clean Linux VM（verify 进行中）、RHEL/Rocky（verify 进行中）、arm64、物理/真机、Inno 内部未直接读、硬断电/磁盘满（F-02）；F-04/F-03/F-02 仍 OPEN。

## 9. 恢复轮（16:15 pause lifted）：29 FI 执行 + F-04 关闭证据复核

- **29 FI**：`verify-29fi-execution-plan-2026-12-23.{md,json}`（执行后：EXECUTED_VERIFY 15 / PARTIAL 11 / NEEDS_MAINLINE 2（E01/E02 P0）/ NEEDS_DRILL 1（C03）；不写 29/29 通过；不默认 waiver、P0 不 waiver）。
  - **A 组 7/7 PASS**（`verify-fi-a-group-2026-12-23`）：A01 rpm 篡改→sums/strict 拒绝；A02 deb/tar 截断→sums+dpkg -x/tar 失败；A03 sums 篡改→strict 拒绝；A04 C+1 冒充 E2→commit-mismatch；A05 SBOM 许可篡改→18 findings（基线 0）；A06 禁用内容 0；A07 审计先于 VM。
  - **Linux clean VM**（`verify-fi-linux-vm-2026-12-23`）：B04 硬断电（安装早期 ~2s，无半装，恢复 clean）；B08 只读 PASS/磁盘满半装 gap；D01 旧 tar 截断/备份冲突→fail-safe + payload 损坏 gap；D03 损坏 manifest 拒绝+恢复；C04 缺 LLVM→doctor rc1/4 errors、--check rc0；D04 标记 1/1/1/0；B09 重复卸载/重装/零残留；B10/D02 工程 hash 保留；E04 回滚启动 PASS。第一轮 49 PASS/4 FAIL 均脚本 bug（C04 路径/cwd；D01/4c 冲突路径）→ fix 轮修正；原始 raw 保留。
  - **FI-B07 PASS**（`verify-fi-b07-rocky10-dnf-2026-12-23`）：Rocky 10.3 SELinux Enforcing + dnf 4.20.0 离线本地 rpm install/remove；E2+LLVM/doctor 0/0/SBOM/零残留/用户文件/AVC=0。
  - **2 个真实 gap（交 Lead/P8；F-02 余项；非本线改 dist）**：**FI-FIND-01**（install.sh 升级/回滚不校验 payload 完整性：0 字节旧 bin/lanc 仍 --force rc0 安装；随后 `lanc --version` 无输出 rc0（bash ENOEXEC 回退）、doctor rc0 无输出 → 静默损坏安装；有效包 --force 恢复；tar 级损坏已在解包捕获）；**FI-FIND-02**（Linux fresh 安装 220MB loop 磁盘满：ENOSPC rc1 但留半装无 manifest；--uninstall/--force 拒绝；手工 rm 恢复；错误消息明确）。
  - **待（不默认 waiver）**：E01/E02 P0（候选 conformance/差分/探针；H3 8h 今晚 22:00 Lead）；C03 抓包；Windows clean VM 注入（Lead/用户）；物理/arm64/真实断电（ENV_BLOCKED/用户签）；Inno 内部（限制）；Linux 后期中断/Windows 中断。
- **F-04 带限制关闭证据复核**：`verify-f04-closure-evidence-review-2026-12-23.md`——对照 `f04-closure-with-limitations-2026-12-23.md`（用户签核）：证据存在/数字一致/限制逐项确认（物理/arm64/Inno 内部/硬断电/同 VM 无快照/RHEL 9 不支持/C 历史无 SBOM/同版本 0.1.0 升级回滚/D16 观察）；**不代签；待 independent 最终复核 + Lead/用户落库**；**不写 F-04 全过**；**F-03 保持 OPEN**。
- **readiness c2**：REL-07 MISSING→PARTIAL；counts **EVIDENCE 4/PARTIAL 22/MISSING 0/ENV 4/BLOCKED 1/DEFECT 0**；release_gate_ready=false；C+2 冻结 E2、非 release-ready/未发布；C/C+1/C+2 归档不动；B5 不入；不写通过。
- **后补（Lead `c2ba40e0` / independent P9 `8c4550f3`）**：**F-04 = CLOSED_WITH_LIMITATIONS**（用户签核 + independent P9 最终复核；非全过；限制 7 项保留；§1.4 更新为“Linux 子集已做（含 2 gaps）；Windows/物理/安装后期未做”）；**F-03 保持 OPEN**；**FI-FIND-01 阻断/P1-or-P0-candidate 待 independent P10 定级**（不写“非 P0”轻放）；**FI-FIND-02 F-02**；待修已登记（repair owner）；**verify 待命**：repair 修复交付后 clean VM 复测 FI-FIND-01/02（截断 payload 拒绝/恢复/无静默损坏；ENOSPC 半装清理/安全卸载）；Linux 安装后期中断（可选/排期）；C03 抓包窗口；Windows clean VM FI 批次（Lead/用户）；E01/E02 P0（主线/H3 22:00）。IR-29/IR-30（P9 新，P2）。

## 7. 边界/限制

只读审计 + 归档/宿主 env 代理 smoke（`Man大文件` 不入库）；未改 dist/CI/核心/C+2/C+1/C 归档；clean Win11 由 Lead（VM；离线）；verify 宿主 env 代理（非 clean VM）；Inno 内部未直接读；API 匿名 rate limit（12:54–13:46）：release jobs/E2 CI check-runs 待回填（release 状态以 provenance+Lead 确认为准）；审计 self-consistency；C+2 候选未冻结收口；不写 release-ready/F-04 通过；Gate-L NOT_PASSED；1.0 未完成；无发布；P0 不 waiver。
