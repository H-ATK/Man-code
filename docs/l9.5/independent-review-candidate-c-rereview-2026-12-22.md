# 独立评审 P6：候选 C 冻结复评（task-19；C=`b1d569b8`；2026-12-22 22:3x）

> 角色：独立评审 AI `independent-review`（**L2 只读**；候选 C 复评；不跑 cargo/check/QEMU/VM/构建/安装器；不改被审对象；只写 `docs/l9.5/independent-review-*`）。
> Lead 冻结候选 C = **`b1d569b8`**；本评审独立手段：git/本地文件/JSON 只读；**匿名 GitHub API**（run/ jobs/ check-run 注解/ dev-latest assets/ digest）；本地 `Man大文件\f05-devlatest-b1d569b8` 9 项资产只读 `install-verify-artifacts -Strict` + provenance/sums/manifest 核对；readiness p16/EV p8 读取。
> 结论：**Gate-L NOT PASSED；1.0 NOT COMPLETE；NOT READY TO RELEASE；P0 不 waiver；L2 保持；候选 C 已冻结（b1d569b8）但 Gate-L/1.0 不通过；不宣告发布。** 本轮新增：**IR-22 [P2] 审计深度/自洽限制**、**IR-23 [P2] post-C 范围（B5-R1 QEMU CI Stage2 不入 C）**；**IR-21、IR-05、IR-15、IR-18、IR-19 → CLOSED_BY_REVIEW**；F-01/F-03 仍 `FIXED_AWAITING_REVIEW`/OPEN（F-04 待做）；IR-04/06/09/10/11/12 未关闭；P0 全 OPEN。

---

## 1. 候选 C 固定与一致性（独立核对）

| 项 | 结果 |
|---|---|
| C | **`b1d569b8`**（`fix(dist): 修复 AI 477`；2026-12-22 21:24:03 +0800）；**祖先**：a7ae78bf / f32dc2ca / 404c0fe9 / 34ce4f98 / 9f5383d7 / 0e955da6 / 3b28db3e / a2443e97 均为 b1d569b8 祖先（`git merge-base --is-ancestor` 全 0；独立验证） |
| C 内容 | F-05 hook（a2443e97：release.yml portable+审计+provenance）+ R7 观察期退出/blocking（404c0fe9/34ce4f98）+ M-01（9f5383d7）+ H2 nightly（0e955da6）+ QEMU CI Stage1 观察（3b28db3e）+ 477（卸载空中间目录/硬杀手工恢复）+ F-02/473-476；**无 crates 核心改动**（477 为 dist/windows/install.ps1 + 测试/文档） |
| post-C（不属 C） | HEAD/工作树 = `05538915`（verify P15）；`b1d569b8..HEAD` 仅：`.github/workflows/ci.yml`、`scripts/check.ps1`、`scripts/verify-*`、HANDOFF/KNOWN_PITFALLS、docs/（l6/l7/l9.5）、status、三环/待修/17/21；**无 `crates/**`、无 `dist/**`、无 `release.yml`**（独立 `git diff --name-status` 核对）→ **post-C 不混入 C** |
| C 的 CI/release | **ci run `51068716438`（head b1d569b8）completed/success**（13:24:24Z–13:37:57Z；4 jobs 全 success；linux-full blocking 全步 success；audit notice 见 §3）；**release run `51068716346` success**（13:24:24Z–13:39:59Z；2 jobs；见 §2） |
| dev-latest | 独立 API（22:34）：**9 assets，全部与 C 一致**；updated 13:39:53Z；512 之后**无新 release run**（release list 最新=512；post-C 提交未触发 release）→ **dev-latest 在快照时点稳定为 C 集**（`SHA256SUMS` 5 行含 portable 新行、不含 provenance；`SHA256SUMS-linux` 3 行） |
| 9 资产（API digest = 本评审/verify 下载 hash = sums/provenance） | full `71f1f384…`/153,457,027B；**portable 新 `cb3280e8…`/1,839,485B**（旧 `baee3aba…`/834,480 已替换）；Inno `94a8c480…`/89,787,847B；tar `802addbf…`/174,031,668B；deb `9eeb81ae…`/172,845,354B；rpm `e4415cf1…`/129,310,021B；`SHA256SUMS` `15f87f0d…`/514B；`SHA256SUMS-linux` `15cb9514…`/291B；`release-provenance.json` `3ed9c0e0…`/6,205B |

**C 固定结论**：C=`b1d569b8` 固定/一致；post-C 变更不混入 C；dev-latest C 集稳定（快照 22:34）。**注意**：dev-latest 为滚动预发布，若后续 release 再触发可能覆盖；C 证据以存档（`Man大文件\f05-devlatest-b1d569b8`、`verify-f05-*`、provenance 存档、本次审计）为准；建议在下一 release 前保持 dev-latest 不动或另行归档（见 §11）。

---

## 2. F-05 / IR-21 关闭意见（→ `CLOSED_BY_REVIEW`）

**独立端到端核对（API + 本地）**：
- **release run `51068716346`（head b1d569b8，run_number 512）completed/success**；jobs：`linux-full (ubuntu)` success（build full/deb/rpm + Sanity install/erase + Upload all success，13:29:46–13:35:42Z）；`windows-full (windows)` success（**Build+package full → Build portable → Re-stage full for Inno → Inno Setup → FULL Inno acceptance → clean-PATH sanity → Upload + merged SHA256SUMS → Audit dev-latest set + generate/upload release-provenance**，步骤 1–12 全 success，13:35:45–13:39:58Z）。
- **9 资产**：API digest/大小/updated 与 C 一致（见 §1）；本地 `Man大文件\f05-devlatest-b1d569b8` 9 文件大小/哈希与 API/sums/provenance 一致。
- **本地独立 Strict**：`install-verify-artifacts -ArtifactsDir <C 9-set> -ExpectCommit b1d569b8 -Strict -NoWrite` → **exit 0 / OK**；唯一 note=`release-provenance.json` 未列入 sums（预期：provenance 自引用排除）；findings=0。
- **sums**：`SHA256SUMS` 5 行（deb/rpm/full/portable/Inno；不含 provenance）；`SHA256SUMS-linux` 3 行（rpm/tar/deb）；逐行 = API digest = 本地 hash。
- **provenance**（`3ed9c0e0…`，6,205B；schema `man-release-provenance/v1`）：`commit.full=b1d569b8…`、`ci.run_id=51068716346`、`run_url` 正确、ref=main/workflow=release；`audit.findings=0`、`audit.verdict=OK(self-consistent)`、`expect_commit=b1d569b8`、`assets=8`、`unlisted_in_sums=[]`、`sums_ok=true`；`is_signed=false`、`is_release=false`。
- **portable 新包**（1,839,485B，7 entries）：`manifest.commit=b1d569b8…`、version 0.1.0、kind portable-zip、host x86_64-pc-windows-msvc、`llvm=unknown`、`llvm_bundled=false`（slim 预期）；bin/lanc 在；LICENSE=MITNC-1.0（含 NO CLAUDE）；SBOM `LicenseRef-MITNC-1.0`；forbidden=[]；`commit_matches_expect=true`。
- **full zip**：448 files、manifest=C、LICENSE/SBOM=MITNC（verify Strict/audit）；**tar/deb**：内部 manifest commit=C、LLVM 23.1.7（verify 解包核对）；**rpm**：仅魔数/sums/API/provenance（无 rpm 工具；CI run 512 step 12 rpm 解包/--root 断言）；**Inno**：内部未本地读（CI step 9 FULL Inno acceptance + step 10 clean-PATH success + digest/provenance 绑定）。
- **verify 独立审计 `05538915`**：9 资产下载审计 OK、strict findings=0、provenance regen exit 0、readiness p16 REL-02=EVIDENCE_PRESENT；与本评审一致（本评审独立 API/Strict 复核，不唯 verify 声明）。

**判定**：**F-05/IR-21 → `CLOSED_BY_REVIEW`（P2）**。理由：F-05 缺口（release.yml 无 portable/provenance、dev-latest 非一致）已被 a2443e97 + run 512 端到端修复；同 C 9 项一致集、portable 新、provenance/审计/sums/run/commit 全部可复核；post-C 无覆盖。**限制（如实入册，不阻断 F-05 关闭）**：① 审计为 **self-consistency**，不证明 clean VM/安装/升级/回滚/离线（F-04，IR-06）；② **rpm 载荷、Inno 内部未本地读**（CI 断言/acceptance 为间接证据）；③ **Linux 内部 SBOM/许可未本地审计**（tar/deb manifest 已读；SBOM/许可文件未逐项核）；④ provenance **非签名/非发布**（D48；is_signed/is_release=false）；⑤ dev-latest 滚动（需保持/归档）；⑥ **F-06 增强**（解包 tar/deb/rpm manifest/SBOM 审计）见 IR-22。

---

## 3. IR-05 / IR-15 终关（Lead 20:49 口径 + C 绑定；→ `CLOSED_BY_REVIEW`，P1）

**Lead 20:49 决定**：接受 artifact 401 限制 + audit notice/API/源码级 + skip 对账；待 C 绑定 + 独立签核后终关；不重开；GAP-25 整体不关。**本评审独立核对（C 绑定）**：
- **C 的 CI run `51068716438`（head b1d569b8）success**：`linux-full (ubuntu; full workspace v1)` **blocking** 全步 success（Preflight → `--no-run` → cargo test → Ignored gate tests → **Skip/count audit** → Upload；13:24:33–13:31:09Z）；**check-run 注解（独立 API）**：`LINUX-FULL AUDIT: passed=1636 failed=0 ignored=6 rows=144 failed_lines=0 skip_lines=0`（+ Node warning）；另三 job（test ubuntu/arm/windows）success。
- **3 连绿/观察期退出**（P5 已独立 API 核对）：7 跑 `51049235501`/a7ae78bf success；8 跑 `51052629058`/f32dc2ca 4 jobs success；9 跑 `51055034344`/404c0fe9 blocking 首跑 success（audit notice 同）；C 自身 run 再次 blocking success（第 4 绿）→ 连续 3+ 绿、blocking、观察期退出均绑定到 C（C 含 404c0fe9/34ce4f98/3b28db3e）。
- **skip 对账**：1636/0/6/144 vs Windows 1749+6=1755（146 行）；差 **113**=DAP 107+6 Windows 条件（工作区 111=107+4；2 ignored-run 行）；ignored 6=6；failed 0；skip_lines=0；无 SKIP 注解；UEFI 工具无缺失告警；Ignored gate tests 步 success；无未解释跳过（P5 详证；verify P11 + 本评审 API 复核 notice）。**基于 notice/注解/step/源码/API，非日志逐行**。
- **artifact 401 限制**：`linux-full-logs`（run 51055034344 id 17545916516/29,860B/`76e008c5…`）匿名下载 401；Lead 接受该限制并记录；无 token。
- **C 的 QEMU 观察步**：C CI run windows job `Manual QEMU examples + lanc new flow (GL-05) [observe]` success（Stage1；本地 QEMU 8/8 见 B5-R1/B5-R2；Stage2 blocking 为 post-C，见 IR-23）。
- **边界**：GAP-25 整体不关（parse/verify1/moves、night soak、multi-machine、entry_alloca、GL-11 等）；Linux ELF `-g` 可复现/Phase2、fmt/clippy、H2/H3(多晚)、真机/clean VM 待；**IR-05/IR-15 仅就"Linux 宿主原生全量未跑/诊断缺陷"关闭**。

**判定**：**IR-05 → `CLOSED_BY_REVIEW`（P1）；IR-15 → `CLOSED_BY_REVIEW`（P1）**。独立签核：C 绑定成立；3+ 绿/blocking/观察期退出/audit/skip 对账成立；artifact 401 限制按 Lead 接受记录；GAP-25 整体与 Linux 扩展项仍开放。**P1 关闭计数：3（IR-05、IR-15、IR-20）**。

---

## 4. F-03 / F-01 / F-04

- **F-03 在 C 上（候选集 / 发布面）**：**通过（带限制）**——9 资产同 C；Windows full 448/portable 7/sums/Inno、Linux tar/deb manifest=C；Strict findings=0；portable 新 + LICENSE/SBOM；provenance/audit；F-03 的 D107 "一致 CI/dev-latest 集 + Strict + provenance" 目标达成；**本地 `dist/out`（0c7224aa 集）非 C/已标废/仅卫生（IR-20）**。
- **F-03 余项/限制**：F-04 未做；Linux 内部 SBOM/许可未本地审计；rpm/Inno 内部未本地读（IR-22）；F-02 余项（rpm 本地/断电/磁盘真满/离线/clean VM/arm64）；29 例 FI executed=0；F-03 **仍 `FIXED_AWAITING_REVIEW`**（IR-08），待 F-04 + 独立/Lead 复核。
- **F-01（IR-07）**：保持 **`FIXED_AWAITING_REVIEW`/OPEN**；不代签、不提前关闭。**最小关闭条件（P6）**：
  1. C 固定/一致/9 项审计（**已满足**：b1d569b8；§1–2）；
  2. F-03 在 C 上全量（**候选集已满足**；Linux 内部 SBOM/rpm/Inno 不可本地读限制记录；F-04 未做；F-02 余项）；
  3. **F-04 在 C 上**（clean VM/升级-回滚/离线/Inno 完整；VM 标 VM、真机 ENV_BLOCKED）——**未做**；
  4. F-02 余项与 29 例 FI（P0 损失）——未完成；
  5. 独立/Lead 最终复核与签核（本评审出关闭意见，不代签用户/Lead）；
  6. 证据/EV 在 C 上重生成（IR-04）与状态清洗（IR-12/16）。
- **F-04**：**未做**（IR-06 OPEN）；readiness `environment_blockers`：真机/物理 UEFI/板卡/NPU/arm64/物理 air-gap/Fedora-RHEL 真镜像 ENV_BLOCKED；clean Windows VM 需 ISO/许可（GHA windows runner 可作部分 clean-runner 证据）、clean glibc VM 需 cloud image；WSL 轻量 VM≠clean OS；VM≠真机。**F-04 在 C 上做**（Lead 决定）；不写通过。

---

## 5. post-C 范围 / B5-R1（新 IR-23 [P2]）

- **post-C（不属 C）**：B5-R1 `8e24c6b7`（QEMU CI Stage2 **blocking**：ci.yml 去 continue-on-error/[observe]、artifact error；check.ps1 加 manual-qemu-verify Step；全量门 22:07:57–22:25:50 1072.6s 1749/0/6/146；QEMU 8/8；无 crates）；B5-R2 在途；repair 478/479/480（D61 只读/权限回滚失败、硬杀时间点矩阵、F-05 复核/临时卫生）；verify 脚本/证据；docs。**均不混入 C**（独立 diff 核对）。
- **C 的 QEMU 证据**：C CI run 51068716438 windows job `Manual QEMU examples... [observe]` success（Stage1 观察）；本地 QEMU 8/8 记录在 B5-R1（post-C）与 B4 证据；**QEMU CI Stage2 blocking 不在 C**。
- **IR-23 [P2]（新）**：候选 C 冻结于 b1d569b8，**post-C 的 B5-R1 QEMU CI Stage2 blocking 不与 C 绑定**；若 Gate-L/1.0 的 QEMU CI 证据要求 blocking 运行，需 **C+1**（Lead 另定）；当前 C 不因此失效（scope 内），但不得把 8e24c6b7 的 QEMU 8/8/blocking 记为 C 证据。**状态 OPEN（scope 决策）**。

---

## 6. F-02 余项与 29 例故障注入（IR-03 不关）

- **477（C）**：D61 卸载空中间目录修复（Ensure-Dir 逐级 Record-Dir；新安装器×upgrade smoke ALL PASS、旧安装器×新 smoke FAILED 负对照；install-smoke/snapshot 回归）；硬杀探针（~2.3s 强杀：无自动回滚；旧 manifest 已删/B/blob/A-only 缺/用户文件在；备份 8 文件保留；手工恢复后 hash 全对、卸载仅剩用户文件）；如实：硬杀仅备份+手工、磁盘/只读未实测（P6 前）。
- **478（post-C）**：只读/权限失败与回滚失败路径（icacls deny → -Force 升级 exit 1、AUTOMATIC RESTORE FAILED、备份保留、手工恢复可行）；磁盘真满未实测。
- **479（post-C）**：硬杀时间点矩阵（700/1300/2300/2600/5000ms；用户文件始终保留；2300ms 窗口 lanc 不在 PATH；无自动回滚；恢复指引）；断电/磁盘真满未测。
- **480（post-C）**：F-05 侧关闭/一致集复核/临时卫生；**F-05 由本评审关闭（IR-21）**。
- **余项**：rpm 本地（WSL 无 rpm/sudo；CI 有断言）、断电/磁盘真满、离线、clean VM、arm64、Inno 完整 full（CI acceptance 有；本地未重复）；**F-02 未全关**；**29/29 FI 目录仍 executed=0**（P0 损失 4 类未隔离验证）；IR-03 OPEN；F-02 余项跟踪于 IR-03/IR-08。

---

## 7. 证据/状态（EV p8、readiness p16、IR-04/12/16）

- **EV p8**（22:27；head 987310eb；candidate=987310eb）：**STALE 9 / OK 3 / MISSING 2**；drift **6**（conformance/realbench/realbench-release=34ce4f98；linux-host-audit=30c05ef6；linux-elf-repro=f4b61818；manifest=34ce4f98，均 ≠ candidate 987310eb）；OK=EV-H3-SOAK-1/2、EV-ARTIFACTS；MISSING=**EV-H3-OVERNIGHT**（多晚 H3/R-04 窗口）、**EV-SBOM-LICENSE**（F-01/发布线）。**EV 未在 C 上重生成**（candidate 为 HEAD，非 C；证据绑旧 commit）→ **IR-04 仍 PARTIAL**；候选 C 证据需在 C 上重生成 EV（stale/missing/drift 清零；EV-SBOM-LICENSE 依赖 F-01/F-04；EV-H3-OVERNIGHT 依赖多晚窗口）、原始门日志/CI 归档、R-06 回填。
- **readiness p16**（22:28；head 56476980 dirty 16）：**EVIDENCE_PRESENT 2（REL-01、REL-02）/ PARTIAL 20 / MISSING 2（REL-04、REL-07）/ ENV_BLOCKED 4（GL11D-01/02/03、REL-05）/ BLOCKED 1（GL11D-04）/ DEFECT 2（GL11D-06、REL-06）**；`release_gate_ready=false`；`gate_l=NOT_PASSED`（GL-11 未完成；GL-04a 部分等）；open_p0=GAP-25/07/03；gap_31 OPEN；gap_25/03/07 PARTIAL。**not at C**（head 56476980；dirty 16）；REL-02 因 F-05 一致集升 EVIDENCE_PRESENT；REL-04（真机/物理）MISSING、REL-07（1.0 全项）MISSING；与 IR-06/IR-08 一致。
- **状态/文档残余（IR-12/16）**：manifest commit=34ce4f98（B5-R2/40；未对齐 C/HEAD）、gate_l/open_p1 旧；22 GAP-07 无 R13；17 L277 旧；RN L69 旧（F-02 回滚文案）；candidate-assets 旧 §1–5（0c7224aa）仍保留（§7 新）；HANDOFF 57 行/13,496 字符/1 H1（单份）；HTML 307,605/`c32f8156…` 未变（IR-13 保持关闭）；probe parser 有 strip，但 probe JSON 旧/空 net、readiness ENV 分级未入；IR-16 保持 `FIXED_AWAITING_REVIEW`。
- **B1.0/1.0**：Gate-L NOT PASSED；释放状态 NO_RELEASED_VERSION；1.0 未完成；不发布。

---

## 8. 新发现（P6）

| ID | 严重度 | 标题 | 说明/关闭条件 |
|---|---|---|---|
| **IR-22** | **P2** | F-03/F-06 审计深度限制（self-consistency） | 审计确认 9 资产同 C 的 **自洽**（sums/provenance/zip manifest）；**Linux 内部 SBOM/许可未本地审计；rpm 载荷、Inno 内部未本地读**（CI acceptance/断言 + digest 为间接证据）；full zip 448 文件严格审计、tar/deb manifest 已读。不等于 clean VM/安装/回滚/离线（F-04）。关闭：F-06 增强（解包 tar/deb/rpm manifest/SBOM/许可审计）或 CI 日志/独立解包归档；或 Lead/用户书面接受限制；与 F-02/F-04 区分。 |
| **IR-23** | **P2** | post-C 范围：B5-R1 QEMU CI Stage2 blocking（8e24c6b7）不入候选 C | C 冻结于 b1d569b8；post-C B5-R1（ci.yml QEMU Stage2 blocking + check.ps1；全量门 1749/0/6/146/1072.6s；QEMU 8/8）与 B5-R2/repair 478-480/verify 均不属 C；C 的 QEMU CI 证据为 Stage1 observe + 本地 8/8；若 Gate-L/1.0 要求 QEMU CI blocking，需 C+1（Lead 另定）。关闭：Lead 决定 C 范围/C+1 并记录；不得把 8e24c6b7 证据记入 C。 |

---

## 9. IR 状态（P6；23 发现）

| IR | 严重度 | P5 | **P6** | 依据 |
|---|---|---|---|---|
| IR-01 | P0 | OPEN | **OPEN** | Gate-L NOT PASSED；readiness p16 gate_l NOT_PASSED；不宣告 |
| IR-02 | P0 | OPEN | **OPEN** | GAP-03/07/25 PARTIAL；GAP-25 Linux 子项达成但整体未关；22 GAP 多数 OPEN/PARTIAL；无 waiver |
| IR-03 | P0 | OPEN | **OPEN** | 29/29 FI executed=0；P0 损失未隔离验证；F-02 477-479 为 D61 局部（rpm/断电/磁盘真满/离线/clean VM 余项）；不 waiver |
| IR-04 | P1 | PARTIAL | **PARTIAL** | EV p8 9 stale/3 ok/2 missing/drift 6；candidate=987310eb（非 C）；证据绑 34ce4f98 等；EV-SBOM-LICENSE、EV-H3-OVERNIGHT missing；readiness p16 未在 C；R-06/原日志归档待 |
| IR-05 | P1 | FIXED_AWAITING_REVIEW | **CLOSED_BY_REVIEW** | C 绑定：C CI run 51068716438 success；linux-full blocking + audit notice 1636/0/6/144（独立 API）；3+ 绿/观察期退出；skip 对账无异常；Lead 20:49 接受 401 限制+notice/API/源码级；GAP-25 整体不关 |
| IR-06 | P1 | OPEN | **OPEN** | F-04 未做；clean VM/Fedora/offline/upgrade-rollback/hard-kill 待；ENV 4；真机/物理 ENV_BLOCKED；VM/WSL 部分证据标虚拟 |
| IR-07 | P1 | FIXED_AWAITING_REVIEW | **FIXED_AWAITING_REVIEW**（F-01 保持 OPEN） | C 固定/一致/审计 + F-03 候选集审计 OK；**F-04 未做、F-02 余项、F-03 限制（IR-22）、F-01 签核未做**；不代签 |
| IR-08 | P1 | OPEN | **FIXED_AWAITING_REVIEW**（F-03 未全关） | 候选集在 C 上 Strict OK/9 资产/portable/full/tar/deb manifest=C；余：F-04、Linux SBOM/rpm/Inno 内部（IR-22）、F-02 余项、独立/Lead F-03 复核 |
| IR-09 | P1 | PARTIAL | **PARTIAL** | 候选 C 复评已做（本报告）；L2；R-09/GAP-31 未签；L3 未定；C 通过≠Gate-L/1.0；F-01 未关 |
| IR-10 | P2 | PARTIAL | **PARTIAL** | F-05/IR-21 关闭；CI/release runs 独立 API 核对（C CI 51068716438、release 512）；artifact/logs 401（Linux 按 Lead 接受）；原始 GHA 日志未归档；R-06 回填 |
| IR-11 | P2 | PARTIAL | **PARTIAL** | R-06 CI 实跑：C CI run windows job docs contracts/Conformance/Portable/Smoke success；R-03/BI 单一源、contract-all 重跑仍待；Linux 已核 |
| IR-12 | P2 | PARTIAL | **PARTIAL** | manifest commit=34ce4f98（B5-R2/40）、gate_l/open_p1 旧、22 GAP-07/GAP-31、17 L277、RN L69、candidate-assets 旧节、历史标签；HANDOFF 单份；HTML 未变 |
| IR-13 | P2 | CLOSED | **CLOSED_BY_REVIEW** | HTML 307,605/`c32f8156…` 未变；P8 未改 |
| IR-14 | P2 | CLOSED | **CLOSED_BY_REVIEW** | HANDOFF 57 行/13,496 字符/1 H1 单份；再追加旧副本即重开 |
| IR-15 | P1 | FIXED_AWAITING_REVIEW | **CLOSED_BY_REVIEW** | 根因修+注解/audit notice 在 C run 独立核；3+ 绿/blocking/观察期退出/skip 对账；401 限制接受；GAP-25 整体不关 |
| IR-16 | P2 | FIXED_AWAITING_REVIEW | **FIXED_AWAITING_REVIEW** | 残余：17 L277、RN L69、22 GAP-07、readiness ENV 分级、probe JSON 旧/空 net、candidate-assets 旧节 |
| IR-17 | P2 | CLOSED | **CLOSED_BY_REVIEW** | GAP-33；F9 修；路由更新 |
| IR-18 | P2 | OPEN | **CLOSED_BY_REVIEW** | D107 一致集在 C 成立（9 资产/Strict/provenance）；F-03 Linux 3 在 C（tar/deb manifest=C、rpm magic/sums/API+CI、SBOM 限制 IR-22）；F-04 另计 IR-06；本地 pre-audit 标废/IR-20 关闭 |
| IR-19 | P2 | OPEN | **CLOSED_BY_REVIEW** | 候选 C 冻结 b1d569b8（>a7ae78bf；含全部要求提交+F-05 hook+477）；post-C 不混入；dev-latest=C 稳定；C+1 由 Lead 另定（IR-23） |
| IR-20 | P1 | CLOSED_BY_REVIEW | **CLOSED_BY_REVIEW** | 污染→恢复字节一致（788f5538/89,712,234B）→独立 Strict OK→verify 复审 OK（c6641c86/p13-p14 1/21/2/4/1/2）→475/476 守卫；本地 pre-audit 标废/不作 F-01/F-03 依据；再污染即重开 |
| IR-21 | P2 | OPEN | **CLOSED_BY_REVIEW** | F-05 端到端：run 512 success；dev-latest 9 项一致 C；portable 新 `cb3280e8…`；provenance `3ed9c0e0…` commit/run/sums_ok/audit0/is_signed=false/is_release=false；Strict OK；限制：self-consistency、rpm/Inno/Linux 内部（IR-22）、F-04、非签名/非发布、rolling dev-latest |
| **IR-22** | **P2（新）** | — | **OPEN** | F-03/F-06 审计深度：Linux 内部 SBOM/许可未本地审计；rpm/Inno 内部未本地读；self-consistency；不 vouch clean VM/F-04 |
| **IR-23** | **P2（新）** | — | **OPEN** | post-C B5-R1 QEMU CI Stage2 blocking（8e24c6b7）不入 C；若要求 blocking 则 C+1；不得记入 C 证据 |

**计数**：`CLOSED_BY_REVIEW` **9**（IR-05/15/20 P1；IR-13/14/17/18/19/21 P2）；**P0 0 关闭；P1 3 关闭（IR-05、IR-15、IR-20）；P2 6 关闭**；`FIXED_AWAITING_REVIEW` 3（IR-07、IR-08、IR-16）；`PARTIAL` 5（IR-04、IR-09、IR-10、IR-11、IR-12）；`OPEN` 6（IR-01/02/03 P0；IR-06 P1；IR-22/23 P2）。**结论：Gate-L NOT PASSED；1.0 NOT COMPLETE；NOT READY TO RELEASE；P0 不 waiver；L2 保持；候选 C 已冻结（b1d569b8）且发布面一致，但 Gate-L/1.0/发布不通过；不宣告。**

---

## 10. 候选 C 证据包 / 关闭清单（P6）

**已达成**：C=b1d569b8 固定；9 项一致 CI/dev-latest 集（run 512）；portable 新 + provenance；严格审计 findings=0；portable manifest=C/MITNC/SBOM；provenance commit/run/sums_ok/audit0/is_signed=false/is_release=false；Linux 3 在 C（tar/deb manifest=C；rpm CI 断言）；C CI run 51068716438 success（linux-full blocking + audit notice）；F-05/IR-21、IR-05/15、IR-18/19/20 关闭；本地 pre-audit 标废；post-C 不混入；dev-latest 稳定 C；F-04 待。

**未达成/待做**：
- [ ] **F-04 在 C 上**：clean Windows VM/ISO 或 GHA clean-runner 口径、干净 glibc VM/cloud image、Fedora/RHEL（或如实 ENV_BLOCKED）、离线安装、升级/降级/回滚演练、Inno 完整安装/卸载（CI acceptance 已有部分）；VM 标 VM；真机/物理 ENV_BLOCKED；完成后回填 F-04/IR-06。
- [ ] **EV 在 C 上重生成**：EV p8（9 stale/3 ok/2 missing/6 drift；candidate=987310eb）→ 在 C/收口 head 重生成，清零 stale/drift；EV-SBOM-LICENSE、EV-H3-OVERNIGHT（多晚/窗口）；manifest 对齐 C；readiness 在 C 重跑（p16 head 56476980 dirty 16）。
- [ ] **IR-22**：F-06 增强（tar/deb/rpm manifest/SBOM/许可解包审计）或归档 CI 解包/审计证据；或 Lead/用户书面接受限制。
- [ ] **IR-23**：Lead 定 C 范围：是否将 B5-R1 QEMU CI Stage2 blocking 纳入候选（C+1）并记录；当前 C 不包含。
- [ ] **F-02 余项/29 例 FI**：rpm 本地、断电、磁盘真满、离线、clean VM、arm64、Inno 完整；29/29 executed=0（P0 损失）——P0 不 waiver。
- [ ] **IR-12/16**：manifest commit/gate_l/open_p1、22 GAP-07/GAP-31、17 L277、RN L69、candidate-assets 旧节、readiness ENV 分级、probe JSON、历史标签；HANDOFF 保持单份；HTML 不变。
- [ ] **F-01 最终关闭**：F-03 候选集✅ + F-04 + F-02 余项 + 独立/Lead 签核（本评审不代签；F-01 当前 `FIXED_AWAITING_REVIEW`/OPEN）。
- [ ] **R-09/GAP-31**：用户/Lead 签核；L2/L3 定级；GATE-L 条件（GL-11 等）另行；1.0 NPU GAP-32a 模拟基线（不属 Gate-L；无实现）/GAP-32b 后置；真机 ENV_BLOCKED。

---

## 11. 需 Lead/用户决策

1. **F-04 窗口/口径**：是否以 GHA clean-runner（windows/ubuntu）+ 本地 QEMU Alpine/WSL 作"部分 VM 证据"并如实标虚拟/限制（真机/物理 ENV_BLOCKED），还是等 cloud image/ISO；F-04 与 F-01/F-03 关闭时点。
2. **EV 重生成窗口**：在 C（或收口 head）重生成 EV/readiness；EV-H3-OVERNIGHT（多晚）与 EV-SBOM-LICENSE 的 owner/时点；manifest 对齐；R-06/原始日志归档。
3. **IR-22**：F-06 增强（解包 tar/deb/rpm manifest/SBOM）还是书面接受限制。
4. **IR-23/C 范围**：B5-R1 QEMU CI Stage2 blocking 是否纳入候选（C+1）；当前 C=b1d569b8 是否即作为 Gate-L/1.0 验收候选；B5-R2 与后续轮与 C 的关系。
5. **dev-latest 稳定/归档**：下一 release 前保持 dev-latest=C 或归档 C 集（`Man大文件\f05-devlatest-b1d569b8`、verify 审计、provenance 存档）；避免滚动覆盖后 C 证据仅余存档。
6. **F-01/F-03 关闭**：F-04/F-02 余项/IR-22/独立与 Lead 签核顺序；本评审不代签、不提前关闭。
7. **F-02/29 例 FI**：P0 损失四类与 29 例目录执行窗口/隔离环境；不 waiver。
8. **IR-12/16 清洗、L2/L3、R-09/GAP-31、GAP-25 整体、NPU 32a/32b、真机 ENV_BLOCKED**。

---

## 12. 在途/限制/诚实声明

- **在途/未覆盖**：F-04（未做）；clean VM/Fedora/离线/升级回滚/Inno 完整（未跑）；rpm 本地/断电/磁盘真满（未跑）；29 例 FI（0/29）；EV 未在 C 重生成；readiness 未在 C；原始 GHA 日志/artifact（401；Linux 按 Lead 接受；未逐行）；Linux 内部 SBOM/许可、rpm/Inno 内部（IR-22）；B5-R1 QEMU CI Stage2（post-C，未入 C；本地/CI 记录未独立核）；B5-R2 在途；candidate-assets 旧节/manifest/17/RN/22 未清洗；L3 未定；真机/物理 ENV_BLOCKED。
- **本评审未跑**：cargo/check/QEMU/VM/构建/安装器/WSL；未改被审对象；只写 `docs/l9.5/independent-review-*`；未下载大件（使用 verify 下载的 C 9 项 + 本地只读 Strict；API/哈希核对）；匿名 API 无 token。
- **不作为通过依据**：本机/夹具/VM ≠ clean VM/真机；self-consistency ≠ 安装/回滚/离线；候选 C ≠ Gate-L/1.0/发布；B5-R1 8e24c6b7 的 QEMU 8/8 不记入 C。
- **结论**：**Gate-L NOT PASSED；1.0 NOT COMPLETE；NOT READY TO RELEASE；P0 不 waiver；L2 保持；候选 C 已冻结 b1d569b8（发布面一致/可审计），但 Gate-L/1.0 未通过；不宣告候选 C 通过/Gate-L/发布。**
