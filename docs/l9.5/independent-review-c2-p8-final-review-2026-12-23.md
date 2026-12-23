# 独立评审 P8 收口：候选 C+2（E2=`be292d70` / 源 F2b=`dee27428` / base C+1 E=`6881e9a3`；2026-12-23 13:0x–13:4x）

> 角色：独立评审 AI `independent-review`（**L2 只读**；不跑 cargo/check/QEMU/VM/构建/安装器；不改被审对象；只写 `docs/l9.5/independent-review-*`）。
> 触发：Lead 13:0x「C+2 就绪，启动 P8 收口复核」。独立手段：git 拓扑/diff/tree hash；归档 `Man大文件\candidate-c2-be292d70`（9 项 + provenance）只读 Strict/zip/SDK 清点；clean Win11 raw 日志/Lead md；C+2 gate 文档（E2 树）；verify C+2 工作树证据（Strict/audit-packages/WSL rpm/clean-SDK inventory+hello/repair-smoke/CI/release 快照，audit 时 verify 尚在提交中）；验证 C+1 clean VM/Fedora 报告；**匿名 GitHub API 本轮被限流（403）→ release/CI 以归档/provenance/verify 快照为准，不伪称 API 复核**。
> 结论：**C+2 是 C/C+1 的定向修复候选（修 482/483：Windows SDK release libs 误排/uuid.lib + clean-SDK 守卫/smoke）；IR-26 的 Windows 复测在 C+2 上通过（clean Win11 full/Inno `lanc build hello` exit0 + hello.exe 运行 exit0）；C+2 9 项/归档/Strict/provenance/clean-SDK/交付一致；但 F-03/F-04/F-02/H3/29 FI/P0 仍 OPEN，C+2 未宣告 release-ready/候选通过（Lead/用户定 C+2 冻结）；F-01 保持 CLOSED_BY_REVIEW；Gate-L NOT PASSED/1.0 未完成/无发布；P0 不 waiver；L2。**

---

## 1. C+2 身份/范围（独立核对）

| 项 | 结果 |
|---|---|
| 拓扑 | **C+2 源 F2b=`dee27428`**（`fix(dist): C+2 源 F2b——clean-SDK link smoke 增 -RequireAll28`）＝ **F2=`849fe8df`**（repair 482：`dist/package.ps1` + `clean-sdk-link-smoke.ps1` + `docs/l7/release-clean-sdk-link-smoke.md`）+ repair 483（`-RequireAll28`+文档）；**E2=`be292d70`**＝F2b+3 文件（`candidate-c2-gate`、`evidence-counts`、`manifest`）；base=C+1 **E=`6881e9a3`**；base C=`b1d569b8` |
| diff（独立 git） | `E1→F2`：3 文件（`dist/package.ps1`、`dist/windows/clean-sdk-link-smoke.ps1`、`docs/l7/release-clean-sdk-link-smoke.md`）；`F2→F2b`：2 文件（smoke + docs）；`F2b→E2`：3 文件（gate/counts/manifest）；**`E1→E2` 共 6 文件**；**`crates`/`Cargo.*`/`ci.yml`/`check.ps1` 0；`dist/linux` 0**；**无 B5**（B5 祖先全 false）；**crates tree：C/E1/F2b/E2 同为 `09c077b0…`**（=C+1；C+2 未改 Rust） |
| 归档 | `Man大文件\candidate-c2-be292d70`：9 资产 + `ARCHIVE-SHA256.json`（generated 13:03:07Z；release_run 51250121568；source dee27428；base 6881e9a3）+ README/audit/download/rpm logs；**C/C+1 归档未动**（C 10 文件、C+1 14 文件） |
| 与本轮缺陷关系 | C+2 针对 **IR-26/IR-27**（uuid.lib/28 release libs/clean-SDK）；C+1 缺陷候选（E=6881e9a3）保留为缺陷证据；C+2 不含 B5（IR-23 继续）；F-01 元数据结论沿用（IR-07 closed） |

---

## 2. C+2 构建产物/归档独立核对

- **9 项（archive；独立核对 SHA256/大小 = ARCHIVE-SHA256 = sums = verify）**：full `2bf9c95a…`/157,188,490B；portable `a40e4a18…`/1,839,481B；Inno `faef1cec…`/91,259,524B；tar `b5d58f0d…`/174,039,594B；deb `a1bf8ec8…`/172,850,022B；rpm `d57859f5…`/129,311,749B；`SHA256SUMS` 514B（5 行含 portable、不含 provenance）；`SHA256SUMS-linux` 291B（3 行）；provenance `9dd0bf98…`/6,213B。
- **本评审独立 Strict**（`install-verify-artifacts -ArtifactsDir <archive> -ExpectCommit be292d70 -Strict -NoWrite`）：**OK/exit 0**；仅 note 归档附加文件（ARCHIVE-*/日志/provenance）未列 sums，非 finding；5 资产 hash 匹配。
- **provenance（本评审读）**：`commit=be292d70`、`ci.run_id=51250121568`、`is_signed=false`、`is_release=false`、assets=8、audit findings=0/verdict OK；**源 F2b/标识 E2**（repo manifest@E2 commit=F2b、tests=1749、candidate_c=C+2；资产/包内 commit=E2）。
- **full zip 独立清点**：477 entries；**`uuid` 条目 9 个（含 `Uuid.Lib`）**；**旧过滤误排的 28 个 release lib 全在（28/28，missing=[]）**；`um` 454、`ucrt` 6、`msvc` 3、`clang` 1；无 debug `*d.lib` 混入；`ucrt.lib` 在；`manifest.json` commit=E2/llvm 23.1.7/files=476（verify 清点一致）。
- **verify C+2 审计（工作树证据；audit 时未提交/verify WIP）**：Strict（audit dir `candidate-c2-be292d70-audit`）findings 0；`audit-packages.py` tar/deb manifest=E2、LLVM 23.1.7、findings 0；**WSL rpm 6.0.1 23 PASS/0 FAIL**（30 路径、`%{LICENSE}=MITNC`、payload E2+LLVM 23.1.7、doctor 0/0、SBOM 两路径 14 文件）；**clean-SDK inventory `-RequireAll28`**（entries 477/libs 464/um 454/ucrt 6/msvc 3/clang 1；uuid leafs 9）；**clean-SDK hello smoke PASS**；**repair-smoke（full+Inno 安装树）PASS/fail 0**；**C+1 对照 FAIL（uuid.lib 缺失/28 缺失）** → F2P 成立。
- **release/CI**：**release `51250121568`**（workflow_dispatch candidate-c2@E2；verify 快照 13:03:05：completed/success inferred from provenance；**API 本轮 403 限流未直接复核**）；provenance run_id 一致；**CI**：F2 run `51244156779` success、F2b run `51247221910` success、**E2 run `51249876607` 在 verify 快照（12:47）为 in_progress（待回填）**；C+2 CI 不含 B5 改动（candidate-c2 ci.yml=C+1 树）。

---

## 3. C+2 本地门（attempt1 失败/attempt2 通过；独立读 E2 gate 文档）

- **attempt1（如实失败）**：12:19:41–12:27:28；`check.cmd` FAILED exit 1；**唯一失败 `no_alloc_rejects_indirect_calls`**（`crates/lanc/tests/checks.rs`）；**单独重跑通过（0.83s）**；C+2 crates/Cargo=C+1（C+1 门 1749/0/6 通过）；当时 Win11 VM/其他负载在跑，另有 >60s 测试；repair 判为并行负载 flake（原始日志保留）。
- **attempt2（通过；计数依据）**：12:28:45–12:45:04（~979s）candidate-c2 @ dee27428 → **QUALITY GATE PASSED/exit 0；1749 passed/0 failed/6 ignored**（tests 1753/ignored 6/cargo-passed 1747/reruns 2；bins 129；QEMU boot smoke PASS；**未单列 QEMU 8/8，不宣称**）。
- **本评审意见**：attempt1 失败不得隐去；**attempt2 清洁通过 + attempt1 单测独立通过**支持 flake 判断，但 **flake 根因未定位**（并行负载/超时敏感）；**新增 IR-28 [P2]**（测试可靠性/flake 追踪：`no_alloc_rejects_indirect_calls`；建议在 CI/门中观察，若复现则 triage；不阻断 C+2 计数，但不得把 attempt1 当通过）。C+2 计数实测于 C+2 源树（不抄 C/C+1/B5）；manifest.commit=F2b（源约定）、candidate=E2。

---

## 4. clean Win11 C+2 正式复测（IR-26 复测项）

- **Lead 证据**：`docs/l9.5/f04-windows-clean-vm-c2-2026-12-23.md`（main `3b0b94e2`）+ raw `Man大文件\f04-windows\f04-win-c2test.log`/`verify-f04-windows-clean-vm-c2-raw`；同一 clean Win11 LTSC 26100 VM（Hyper-V Gen1），**测试前清 C+1/预测试残留、无 Man 安装、桌面仅 `ManC2`**；**无 Hyper-V checkpoint**（junction 存储 0x80070005；非全新 OS 重装；VM 限制如实记录）；离线（Ethernet disabled）；C+2 资产 hash=归档。
- **本评审读 raw 关键字段**：`full_build` exit 0（输出"已构建 hello → …hello.exe"）、**`full_hello_exit`=0**、`inno_build` exit 0、`inno_residue=[]`、`offline=disabled`、`full_doctor`/`inno_doctor` exit 0（0 errors/0 warnings）、`inno_install_exit`=0、`inno_uninstall`/prefix 清除、`portable_version`=commit E2、`guest`=Windows 11 Enterprise LTSC build 26100；`desktopBefore=ManC2`。**与 C+1 缺 uuid.lib 失败形成对照（Lead md §"与 C+1 缺陷对比"）**。
- **判定**：**IR-26 的 Windows 复测项满足**（clean Win11 full/Inno build hello + hello.exe run PASS；doctor/version/new/check/Inno 安装卸载零残留/离线）；**F-04 剩余**：Windows 升级/回滚/持久 clean Windows/Inno 内部、C+2 clean Linux VM、RHEL/Rocky、arm64、物理/真机（ENV_BLOCKED）；**F-04 保持 OPEN**。

---

## 5. F-04 / F-03 关闭意见（不代签；不预设通过）

**F-04 现有证据（本评审汇总）**：
- **Windows clean Win11**：C+1 缺 uuid.lib（fail）→ **C+2 PASS（build/hello/doctor/Inno install-uninstall/离线）**；**未做**：升级/回滚、持久 clean Windows、Inno 内部；VM 非全新重装/无 checkpoint（限制记录）。
- **Linux clean VM**：C clean VM 41P/12F（env 1+tool 11，0 产品缺陷）；**C+1 clean VM 59 PASS/0 FAIL/2 NOTE**（Ubuntu 24.04 cloud、TCG、离线；tar 安装/doctor/SBOM/卸载；**真实升级 C→C+1→回滚 C**；deb 安装/升级/卸载、双 SBOM；NOTE：rpm --root 未在 VM（WSL/CI 覆盖）、hello 未在 VM 有效断言（TCG 环境限制，CI/release 覆盖））；**C+2 clean Linux VM 未跑（verify 进行中）**。
- **其他**：**Fedora 43 clean VM（C 资产）28 PASS/0 FAIL**（原生 rpm 安装/查询/校验/卸载、tar；C 非 C+1/C+2；镜像已过 EOL 环境注）；**RHEL/Rocky 未做**；**arm64 未做**；**物理/真机/物理 air-gap ENV_BLOCKED**。
- **F-02**：Fedora 原生 rpm 已验；C+1 clean VM deb/tar 升级回滚已验；余：断电/磁盘真满/离线（物理）/clean Windows 升级回滚/arm64/Inno 完整；**29/29 FI executed=0**；P0 不 waiver。

**本评审意见（F-04/F-03）**：
- **F-04：仍 OPEN，不建议此时关闭**——虽然 **C+2 Windows clean VM 的关键阻塞（uuid.lib）已清除**、C+1 clean VM/Fedora 已补，但 **F-04 余项仍实质存在**：C+2 clean Linux VM（未跑）、Windows 升级/回滚/持久/Inno 内部、RHEL/Rocky、arm64、物理/真机（ENV_BLOCKED）、clean-VM hello/rpm payload 的环境限制记录。若 Lead/用户决定以"已记录 ENV_BLOCKED/环境限制"方式关闭 F-04，须逐项书面接受（RHEL/Rocky/arm64/物理/Windows 升级回滚等），并在 F-04 结论显著标注；**本评审不代签**。
- **F-03：仍 OPEN（IR-08 → `FIXED_AWAITING_REVIEW`）**——C+2 修复了 C+1 Windows 打包缺陷（IR-26/27 可关），候选集功能/审计/交付面恢复；但 F-03 依赖 F-04、F-02 余项、H3-overnight、IR-22/F-06 限制（Inno 内部/rpm WSL/self-consistency）、C+2 EV/readiness、独立/Lead 签核；**不写"F-03 全关"**；待上述完成后出关闭意见。
- **F-01**：保持 `CLOSED_BY_REVIEW`（Lead 签核；元数据/SBOM 独立于 Windows 打包库缺陷；C+2 延续 SBOM/许可；限制仍入册）。
- **C+2 冻结**：C+2 候选/交付面已就绪（E2=be292d70）；**冻结/采用由 Lead/用户定**；C+2 仍非 Gate-L/1.0/发布；C/C+1 归档为缺陷证据保留；B5 不入 C+2。

---

## 6. IR 状态（P8；28 发现）

| ID | 严重度 | P7/P8 增量 | **P8 收口** | 依据 |
|---|---|---|---|---|
| IR-01/02/03 | P0 | OPEN | **OPEN** | Gate-L NOT PASSED；GAP-03/07/25；29/29 FI=0；GAP-25 整体；不 waiver |
| IR-04 | P1 | FIXED_AWAITING_REVIEW | **FIXED_AWAITING_REVIEW** | C+2 EV/readiness 未生成（verify WIP）；C+1 EV p13/readiness c1；H3-overnight（IR-24）；tree-equiv 已接受；C+2 EV 待回填 |
| IR-05 | P1 | CLOSED | **CLOSED_BY_REVIEW** | C+1/C+2 CI 绑定保留；C+2 CI F2/F2b success、E2 in_progress；401 限制接受；GAP-25 整体不关 |
| IR-06 | P1 | OPEN | **OPEN** | F-04：C+2 clean Win11 PASS（build/hello/Inno/doctor/离线）；C+1 clean Linux VM 59/0/2 NOTE；Fedora C 28/0；**余**：C+2 clean Linux VM、Windows 升级/回滚/持久/Inno 内部、RHEL/Rocky、arm64、物理 ENV_BLOCKED；C+1 缺 uuid 已由 C+2 复测清除 |
| IR-07 | P1 | CLOSED | **CLOSED_BY_REVIEW** | F-01 保持 Lead 签核关闭（限制：C 历史无 SBOM、Inno 内部未读、self-consistency）；C+2 SBOM/许可延续；F-04 非元数据必要 |
| IR-08 | P1 | FIXED_AWAITING_REVIEW→OPEN（IR-26） | **FIXED_AWAITING_REVIEW** | C+2 修复 uuid.lib（28/28 libs、clean Win11 PASS、clean-SDK smoke/guard）；F-03 仍 OPEN（F-04/F-02/H3/IR-22 限制/C+2 EV/签核）；不写"F-03 全关" |
| IR-09 | P1 | PARTIAL | **PARTIAL** | P8 收口已做；L2；R-09/GAP-31 未签；L3 未定；C+2 冻结/关闭待 Lead/用户 |
| IR-10 | P2 | PARTIAL | **PARTIAL** | C+2 release/CI（F2/F2b success；E2 in_progress）；API 限流 403 未直核（以归档/provenance/verify 快照）；GHA 原日志 401（Linux 接受）；R-06/H3 |
| IR-11 | P2 | PARTIAL | **PARTIAL** | R-06 CI 实跑（F2/F2b CI success）；E2 CI 待回填；R-03/BI、contract-all 重跑待 |
| IR-12 | P2 | PARTIAL | **PARTIAL** | main manifest 仍 commit=34ce4f98/tests=1770/round B5-R23/candidate_c=C（C+2 在分支；待冻结对齐）；gate_l/open_p1、22 GAP-07/GAP-31、17 L277、RN L69、candidate-assets 旧节；C+2 manifest@E2 commit=F2b/tests 1749/candidate_c=C+2；HANDOFF 237 行/1 H1（单份）；HTML 307,605 未变 |
| IR-13/14/17 | P2 | CLOSED | **CLOSED_BY_REVIEW** | HTML 未变；HANDOFF 237 行/1 H1；GAP-33 |
| IR-15 | P1 | CLOSED | **CLOSED_BY_REVIEW** | 诊断修复+C+1/C+2 绑定；401 限制接受 |
| IR-16 | P2 | FIXED_AWAITING_REVIEW | **FIXED_AWAITING_REVIEW** | 17 L277、RN L69、22 GAP-07、ENV 分级、probe JSON、candidate-assets 旧节 |
| IR-18 | P2 | CLOSED | **CLOSED_BY_REVIEW** | D107 一致集在 C+1/C+2 成立；C+2 9 项/Strict/provenance；F-03/F-04 另计 |
| IR-19 | P2 | CLOSED | **CLOSED_BY_REVIEW** | C+2=E2=be292d70（源 F2b=dee27428；base E=6881e9a3）；scope diff 核对；C/C+1 归档保留；B5 不入；C+2 冻结由 Lead/用户定 |
| IR-20 | P1 | CLOSED | **CLOSED_BY_REVIEW** | 污染事件关闭；C/C+1/C+2 归档保留 |
| IR-21 | P2 | CLOSED | **CLOSED_BY_REVIEW** | F-05 在 C+2：release 51250121568/provenance E2/9 项/Strict；限制（Inno 内部/rpm WSL/self-consistency/rolling dev-latest） |
| IR-22 | P2 | FIXED_AWAITING_REVIEW | **FIXED_AWAITING_REVIEW** | C+2 Linux tar/deb/rpm SBOM+LICENSE 延续（C+1 修复）；verify audit-packages/WSL 23 PASS；余 Inno 内部/rpm WSL/self-consistency；F-06 或接受限制 |
| IR-23 | P2 | CLOSED | **CLOSED_BY_REVIEW** | C+2 不含 B5（diff 核对；B5 祖先 false；ci.yml 未改）；后续 B5 入候选需 C+3/Lead |
| IR-24 | P2 | OPEN | **OPEN** | H3-overnight/E-over 仍缺（EV-H3-OVERNIGHT）；H2 单批；H3 5×/3×；不伪造 8h |
| IR-25 | P2 | OPEN | **CLOSED_BY_REVIEW** | verify md 已更正 6,205→6,213/`50182398…`（491b951a；IR-25 更正）；JSON/archive 本正确 |
| IR-26 | P1 | OPEN | **CLOSED_BY_REVIEW** | C+2 修复：28/28 release libs（含 Uuid.Lib）；full 477 entries/um 454；clean-SDK smoke/-RequireAll28/repair-smoke PASS；clean Win11 full/Inno build hello+运行 exit0；requiredLibs 构建守卫；release/provenance/归档；C/C+1 保留为缺陷证据 |
| IR-27 | P2 | OPEN | **CLOSED_BY_REVIEW** | 检测缺口已补：clean-sdk-link-smoke（-RequireAll28）+ requiredLibs 构建期守卫 + verify inventory/hello/repair-smoke；C+1 对照 FAIL；**建议** CI/release 增跑 clean-sdk smoke（未强制；build 守卫已防复发） |
| **IR-28** | **P2（新）** | — | **OPEN** | C+2 门 attempt1 单测 flake `no_alloc_rejects_indirect_calls`（12:19–12:27；单跑 0.83s 过；attempt2 1749/0/6；并行负载疑似）；原始日志保留；flake 根因未定位；建议 CI/门观察/triage；不阻断 C+2 计数但不得隐去 attempt1 |

**计数**：`CLOSED_BY_REVIEW` **14**（P1 5：IR-05、IR-07、IR-15、IR-20、IR-26；P2 9：IR-13、IR-14、IR-17、IR-18、IR-19、IR-21、IR-23、IR-25、IR-27）；**P0 0 关闭**；`FIXED_AWAITING_REVIEW` 4（IR-04、IR-08、IR-16、IR-22）；`PARTIAL` 4（IR-09、IR-10、IR-11、IR-12）；`OPEN` 6（IR-01/02/03 P0；IR-06 P1；IR-24、IR-28 P2）；共 **28 发现**；**Gate-L NOT PASSED / 1.0 未完成 / NOT READY TO RELEASE / P0 不 waiver / L2 / 不宣告 C+2 release-ready 或候选通过**。

---

## 7. C+2 收口清单 / 待办

**已达成（独立核）**：C+2=C+1+repair 482/483（package.ps1+clean-sdk smoke+docs），无 B5/crates/CI/dist-linux；crates=C+1；release 51250121568（provenance E2）；9 项一致归档；Strict OK；28/28 release libs/um 454/uuid 9 leafs；full 477 entries；portable/Inno 新；SBOM/许可延续；WSL rpm 23 PASS；clean-SDK inventory+hello/repair-smoke PASS；C+1 对照 FAIL；clean Win11 C+2 build/hello/doctor/Inno/离线 PASS；gate attempt2 1749/0/6（attempt1 flake 记录）；C+1 clean VM 59/0/2；Fedora C 28/0；F2/F2b CI success；C/C+1 归档保留；F-01 保持关闭。
**待办**：
- [ ] **C+2 冻结/采用**（Lead/用户）；C+2 载体归档；main manifest/candidate_c 对齐 C+2（当前 main=34ce4f98/1770/B5-R23/C）；C+2 证据索引。
- [ ] **C+2 EV/readiness**（verify WIP；EV-H3-OVERNIGHT missing；C+2 clean Linux VM verify 进行中）；E2 CI 回填（in_progress）；R-06/原日志/C+2 CI。
- [ ] **F-04 余项**：C+2 clean Linux VM、Windows 升级/回滚/持久/Inno 内部、RHEL/Rocky、arm64、物理 ENV_BLOCKED；C+1 clean VM 的 rpm --root/hello NOTE 由 WSL/CI/release 覆盖；VM 非全新重装/无 checkpoint 限制。
- [ ] **F-03 关闭**：F-04 + F-02 余项 + H3-overnight + IR-22 限制/F-06 + C+2 EV/签核（本评审不代签；不写"F-03 全关"）。
- [ ] **F-02 余项/29 FI/P0**：断电/磁盘真满/离线（物理）/clean Windows 升级回滚/arm64/Inno 完整；29/29 executed=0；不 waiver；GAP-25 整体/GL-11/1.0。
- [ ] **IR-28** flake triage/CI 观察；**IR-24** H3-overnight；**IR-22** 限制接受或 F-06；**IR-12/16** 残余清理；L2/L3、R-09/GAP-31。
- [ ] **不宣告** C+2 release-ready/候选通过/Gate-L/1.0/发布。

---

## 8. 需 Lead/用户决策

1. **C+2 冻结**：E2=`be292d70`（源 F2b=`dee27428`；base C+1 E=`6881e9a3`）；C+2 载体归档；是否保持 C/C+1/C+2 三档；C+1 缺陷候选保留；main manifest/candidate_c 对齐 C+2。
2. **F-04 关闭口径**：严格：等 C+2 clean Linux VM + Windows 升级/回滚/持久/Inno 内部 + RHEL/Rocky + arm64 + 物理（ENV_BLOCKED）后再关；或 Lead/用户书面接受"ENV_BLOCKED/环境限制 + 已记录余项"后关闭（需逐项列明；本评审不代签）。
3. **F-03 关闭**：F-04 + F-02 余项 + H3-overnight + IR-22 限制/F-06 + C+2 EV/签核后出关闭意见。
4. **IR-27 建议**：CI/release 增跑 clean-sdk-link-smoke（当前靠构建期 requiredLibs 守卫 + verify/audit smoke）；是否纳入 CI。
5. **IR-28**：flake triage（`no_alloc_rejects_indirect_calls` 在并行负载下）；CI 观察/门稳定性。
6. **IR-22**：Inno 内部未读/rpm WSL 非 clean/self-consistency 限制接受或 F-06；**IR-25** 已关；**IR-12/16** 残余。
7. **H3-overnight/F-02/29 FI/P0/GAP-25/GL-11/1.0（NPU 32a/32b、真机 ENV_BLOCKED）**；L2/L3、R-09/GAP-31 签核。

---

## 9. 在途/限制/诚实声明

- **在途**：verify C+2 审计/EV/readiness/C+2 clean Linux VM（工作树证据；audit 时未提交）；E2 CI `51249876607` in_progress；C+2 冻结/main manifest；H3-overnight；F-04 余项；F-02 余项/29 FI。
- **限制**：**匿名 GitHub API 本轮 403 限流** → release 51250121568/CI 状态以 verify 快照（release success inferred from provenance；E2 CI in_progress）+ 归档/provenance 为准，未直接 API 复核；clean Win11 复测为同一 VM（清残留、无 checkpoint、非全新 OS 重装）；VM≠真机；portable slim 无系统 LLVM 属预期；Inno 内部未读；rpm 由 WSL 非 clean 补；审计 self-consistency；Fedora 镜像已过 EOL（环境注）；C+2 EV/readiness 未出；E2 CI 待回填。
- **本评审未跑**：cargo/check/QEMU/VM/构建/安装器/WSL/clean-SDK smoke 的实际执行（只读归档/git/文档/zip 清点/Strict）；未改被审对象/归档；只写 `docs/l9.5/independent-review-*`；无 token。
- **不作为通过依据**：attempt1→attempt2 的选择性；C+2 release 成功≠release-ready/Gate-L/1.0；F-03/F-04/F-02/H3/29 FI/P0 未完成；B5 证据不计入 C+2；dev-latest 可能被覆盖（以归档为 C+2 载体）。
- **结论**：**C+2 修复 IR-26/IR-27（Windows uuid.lib/28 libs/clean-SDK），clean Win11 复测 PASS，9 项/归档/审计/交付一致；F-01 保持关闭；F-03/F-04/F-02/H3/29 FI/P0 仍 OPEN；C+2 未宣告 release-ready/候选通过；Gate-L NOT PASSED；1.0 NOT COMPLETE；NOT READY TO RELEASE；无发布；P0 不 waiver；L2。**
