# 独立评审 P4 targeted 只读复核（task-17；2026-12-22 19:40–20:0x）

> 角色：独立评审 AI `independent-review`（L2 只读；task-17 P4 targeted；**候选 C 仍未冻结，不做全量复评**）。
> 范围：F-03 本地 Windows 候选/stage/provenance Strict + 余项；F-01/IR-07 最小关闭条件；Linux full 第 6 跑首因 + 主线 `8a7c77e5`；readiness p7/EV p7；GAP-33/HTML 307,605/IR-16 文案/候选 C 准备。**只读**；未跑 cargo/check/QEMU/VM/构建/安装器；未改被审对象；未抢锁；无 gh/token → 未读 GHA 日志/artifact/dev-latest 实际内容。
> 写入范围：仅 `docs/l9.5/independent-review-*`。不改首期报告/task-9/task-15 结论；不替修复/主线/verify 宣布已修/已通过；不宣告候选 C/Gate-L/1.0/发布；P0 不 waiver。
> 同批：矩阵 P4、状态 JSON P4、候选 C 准备清单 P4 更新、复评计划 P4 增补。

---

## 0. 结论摘要（P4）

**结论不变：Gate-L NOT PASSED；1.0 NOT COMPLETE；NOT READY TO RELEASE；无正式发布；P0（GAP-03/07/25、P0 损失/故障注入）不得 waiver；L2 保持；R-09/GAP-31 未签核；候选 C 未冻结/未就绪。**

- **F-03（本地 Windows 子集）独立核实通过（D107 下仅 = pre-audit）**：`dist/out` 4 资产（full/portable/Inno/SHA256SUMS）与 `dist/stage` 上 `install-verify-artifacts -ExpectCommit 0c7224aa -Strict` → **exit 0 / OK / findings=0**；`dist/provenance.ps1 -Strict` → **exit 0 / assets=4 / sums_ok / unlisted=0 / is_release=false / is_signed=false**；两个 zip：manifest commit=`0c7224aa…`、LICENSE=MITNC-1.0、SBOM=`LicenseRef-MITNC-1.0`；SHA256SUMS 3 行含 Inno。**但 F-03 未全关**：按 **D107**（Lead 19:45，`42c45a33`）候选资产集必须是**一致 CI/dev-latest 发布集**（同 C Windows full/portable/Inno + Linux tar/deb/rpm + `SHA256SUMS` + `release-provenance.json`）；本地 Windows 重建仅 pre-audit、不得与 CI Linux 混用；**dev-latest 19:43/19:48 已部分更新**（Lead 19:51 输入）：Linux 3 新 digest（rpm `bc9c9196…`/tar `44352886…`/deb `45fa32cf…`）+ 新 `SHA256SUMS-linux`（`d2e636c6…`）；Windows full 新 `17c79c2a…`（153,457,029B）、Inno 新 `b1f9177e…`（89,787,193B）；**portable 仍 12-12 旧 `baee3aba…`、仍无 provenance → 仍非一致集**；本地 Windows 4（full 149,973,531/Inno 89,712,234）与 dev-latest Windows（153,457,029/89,787,193）hash/size 不同 → **实证 D107：本地与 CI Windows 构建不同、不得混用**；Lead 后台下载的 Linux 3 与**当前** API/sums 一致（旧预期 `e00d…`/`1e25…`/`c3d0…` 已过时）；F-03 Linux pre-audit 由 verify 用当前 sums 做；**最终候选仍需重发一致集**；F-04 用一致集待做。**新增 IR-18 [P2]（F-03 余项/发布面不一致）**。
- **IR-07/F-01：仍 `FIXED_AWAITING_REVIEW`（未关闭；不代签）**。F-01 元数据修复（`0ad68c9d`）+ F-03 本地 Windows 候选/stage Strict 通过已具备；最小关闭条件见 §3（Linux 3 资产/dev-latest/F-04 的必要性分开列，交 Lead/用户定范围）。
- **Linux full 第 6 跑（`51041842451`/head `35110f54`）**：preflight 过、`--no-run` 过（Linux 编译/链接 OK）、cargo test exit 101；**注解生效**（IR-15 静态根因候选被主线确认并修复 `35110f54`：`shell: bash` 默认 `-e` + `set -uo pipefail` → 注解不可达）；首因 = `find_tool_tests` 2 项硬编码 `C:\`（Unix `parent()` 为空）+ 失败二进制 `manc/audit`、`lanc/const_eval_float_cast`、`lanc/checks`；**`8a7c77e5`** 仅改 `#[cfg(test)] mod find_tool_tests` 2 测试为平台无关（crates 语义/Windows 测试数 1749 未变）+ CI 注解升级（summary+FAILNAMES+PANIC 对）；**`a7ae78bf`（19:46，快照后/本评审未独立审）** 修余 3 失败：main.rs 宿主 ELF 链接补 `-lm`（frem→fmod；const_eval_float_cast）、manc audit 不可写输出路径按平台、checks 删 host 用例按平台 host triple、CI FAILNAMES 精确匹配。**仍未绿**：**第 7 跑（含 `a7ae78bf`？）待回填/新 run 待确认**；skip/覆盖审计未做；IR-15 仍 OPEN，IR-05 仍 OPEN。**新增 IR-19 [P2]（候选 C/资产版本漂移）**。
- **readiness p7**：`EVIDENCE_PRESENT 1 / PARTIAL 21 / MISSING 2 / ENV_BLOCKED 4 / BLOCKED 1 / DEFECT 2`（REL-01 EVIDENCE；GL10-S4/REL-02 PARTIAL；DEFECT=GL11D-06、REL-06；MISSING=REL-04、REL-07；ENV=GL11D-01/02/03、REL-05；BLOCKED=GL11D-04）；open P0=GAP-25/GAP-07/GAP-03；`ready=false`；EV p7：**stale 11 / ok 1（EV-ARTIFACTS）/ missing 2（EV-H3-OVERNIGHT、EV-SBOM-LICENSE）/ drift 8**。
- **IR-17 → `CLOSED_BY_REVIEW`（P2，非 Gate-L 阻塞）**：GAP-33 已登记 F1/F2/F4/F8/**F10（mod 未实现）**（22 L74）；F9 教程已修；F3→GL-04f、F5 文档化、F6/F7 正面；路由文档已更新；不改行为。
- **IR-16 → `FIXED_AWAITING_REVIEW`（P2）**：AGENTS/env-audit §6/17 #3 & L807/release notes/HANDOFF 文案已对齐（VM/GHA 部分、标虚拟、待实跑；真机/物理 ENV_BLOCKED）；**残余**：probe JSON 仍失真（postwsl `parsed.net_interfaces=[]`、`root_entries` 带 ANSI；transcript 权威）、readiness ENV_BLOCKED 未分层（GL11D-01/02/03、REL-05）、17 L277 L7p 旧行、release notes L69（F-02 回滚“待做”）；关闭条件见矩阵。
- **IR-13**：七期 HTML **307,605 B/`c32f8156…`**（18:59:01）= committed-md（`71e69cb9`）重建 → **MATCH**；八期未改；保持 `CLOSED_BY_REVIEW`（P2）。
- **IR-14**：HANDOFF **37 行/4,243 字符/1 个 H1** 单份；无旧副本；保持 `CLOSED_BY_REVIEW`（P2）。
- **关闭数**：`CLOSED_BY_REVIEW` 3 项（IR-13、IR-14、IR-17，均 P2）；**首期 13 项仅 IR-13（P2）关闭；P0/P1 0 项关闭**；未关闭 16 项（IR-01..IR-12 除 IR-13、IR-15/16/18/19）。

---

## 1. 快照/方法

- **快照**：2026-12-22 19:40–19:5x（Asia/Shanghai）；HEAD `a7ae78bf`（修复 Linux 余 3 失败，19:46；本评审写稿时）；关键提交：`cbd5d1b1`（F-03 候选资产/Strict/provenance）、`d01c06ba`（verify P7）、`4d3d0af0`（verify P8）、`42c45a33`（D107 候选资产集口径）、`a7ae78bf`（Linux 余 3 失败修复）、`7b038ba0`（F-02 471 事务化升级）、`e6456fa6`（F-02 470）、`8a7c77e5`（Linux 首因修）、`35110f54`（CI 诊断根因修）、`03f734e6`（status）；docs：`339f4383`（P7）、`71e69cb9`（P8）、`4ae932a4`（F10→GAP-33）、`4ed410a8`（清理 17/RN 旧文案）、`c9512c1d`（WSL 初始化）、`431975d3`（NPU 无卡/GAP-32b 延后）。
- **审计时在途/快照后（未提交/未审，不计证据）**：
  - **主线 B4-R6 正在修余 3 二进制**：工作树 `crates/lanc/src/main.rs`、`crates/lanc/tests/checks.rs`、`crates/manc/tests/audit.rs`、`.github/workflows/ci.yml` WIP；`cargo=2` 在跑；锁 19:45 由主线持有（空内容）→ 与 7th run/余 3 失败（`manc/audit`、`lanc/const_eval_float_cast`、`lanc/checks`）修复一致；**未提交/未审**；7th run 结果/新 run 待回填。
  - **修复 AI 471 `7b038ba0`（19:45，本评审快照后；未审）**：F-02 余项——D61 升级事务化（备份→失败回滚；旧 `-Force` 先删旧再复制的问题已修；smoke 4h 真实冲突故障注入；旧安装器×新 smoke FAILED）；**如实余项**：硬断电/强杀无 journal、磁盘不足回滚路径未实测、Inno 卸载器损坏/离线/Linux/clean VM；证据 `docs/l6/repair-471-*`。→ 本评审 §2.2/IR-03/IR-08 中“-Force 先删后复制/复制期事务回滚未做”已由 `7b038ba0` 处理（**未独立审**；F-02 仍未全关）。
  - **主线 B4-R6 在 `a7ae78bf` 上跑门/预检（19:47 观察：`cargo=2`、`lanc=1`、锁 19:46:42 被主线持有）**：本评审写稿时在跑；结果/7th run 未回填；**未审**；不抢锁/不跑门。
  - verify WSL 脚本 WIP（`scripts/verify-wsl-env.ps1`、`verify-wsl-linux-diag.sh`）与 untracked `verify-install-artifacts-*-f03.json`；Linux 资产下载 **BLOCKED（4d3d0af0；带宽超时）**；WSL Ubuntu 26.04 工具链（Rust/clang/lld/QEMU）安装中/未就绪；docs/主线后续 WIP。
- **只读手段**：`read`/`grep`、`git show/diff/--stat`、静态计数（D0.8 18 文件/5,355 行/91 `#[test]`）、committed-md HTML 临时重建、独立只读复跑 `install-verify-artifacts -Strict -NoWrite`（dist/out、stage）、`dist/provenance.ps1 -Strict`（写 `%TEMP%`，已清理）、zip 内 `manifest.json`/`LICENSE`/`sbom.spdx.json` 读取、读取 verify P7/readiness p7/EV p7 JSON。
- **未做**：cargo/check/全量门/QEMU/VM/安装器/构建/下载镜像；gh/token（未读 GHA 日志/artifact、dev-latest 实际资产、Linux 资产下载）；未跑修复 AI 的安装/卸载/解压实跑（本评审只读核对脚本/产物/审计 JSON；安装实跑为修复 AI/verify 证据）；未改被审文件。

---

## 2. F-03 核对（`cbd5d1b1`；C=`0c7224aa`）

### 2.1 本评审独立只读核对（通过）
| 检查 | 命令/方法 | 结果 |
|---|---|---|
| 候选资产集 `dist/out` | `install-verify-artifacts.ps1 -ArtifactsDir dist/out -ExpectCommit 0c7224aa -Strict -NoWrite` | **exit 0；verdict OK（self-consistent；not a clean-VM/install pass）**；findings 0 |
| stage | `-PackageDir dist/stage -ExpectCommit 0c7224aa -Strict -NoWrite` | **exit 0；OK**；stage manifest commit=C；LICENSE/SBOM/hash 一致 |
| provenance | `dist/provenance.ps1 -ArtifactsDir dist/out -Commit 0c7224aa -AuditJson docs/l9.5/verify-f03-artifacts-2026-12-22.json -Out %TEMP% -Strict` | **exit 0；assets=4、sums_ok=True、unlisted=0、is_release=False、is_signed=False** |
| zip 内容 | 只读打开 full/portable zip | full 449 项：manifest commit=`0c7224aa…0c51`、LICENSE=`MIT + NO CLAUDE License (MITNC-1.0)`、SBOM=`LicenseRef-MITNC-1.0`；portable 7 项同 commit/LICENSE/SBOM |
| SHA256SUMS | 直读 | 3 行（Inno `788f5538…`、portable `a377b477…`、full `c0c73c49…`）；与 dist/out 文件一致（strict 校验） |
| verify 独立审计 | `verify-f03-artifacts/stage/provenance-2026-12-22.json` + `d01c06ba` | findings=0；stage OK；provenance assets=4/sums_ok；与本次独立复跑一致 |

### 2.2 修复/verify 证据（未由本评审复跑安装）
- 修复 `cbd5d1b1`：`docs/l7/release-candidate-assets-2026-12-22.md`、`docs/l6/repair-469-*`：full 解压干净 PATH `--version`=commit C+LLVM 23.1.7、`doctor` 0/0；portable `--version`=C；候选 Inno 静默装（450 文件、PATH 恰一次、卸载项）/clean-PATH doctor 0/0/卸载 residue=0/PATH 恢复——**本机临时 prefix，非 clean VM**；本评审未复跑（不跑安装器）。
- **F-03 未完成/余项（如实）**：
  1. **Linux 3 资产**（`*-full.tar.gz`/`.deb`/`.rpm`，CI run 502@C=`0c7224aa`，在 dev-latest；166/164.8/123.4MB）**未下载到本地**：`4d3d0af0`（verify P8，19:44）记录下载尝试 **BLOCKED**（~2.08MB/min → 476MB 约 3.6–3.8h 超时；API/sums 摘要核对通过；dev-latest 非候选集事实）；本评审未下载/未访问 GitHub → 未本地解包核对/未本地全量 Strict。**Lead 19:51 输入**：dev-latest 于 19:43/19:48 更新 Linux 3 新 digest（rpm `bc9c9196…`/tar `44352886…`/deb `45fa32cf…`）+ 新 `SHA256SUMS-linux`（`d2e636c6…`）；**Lead 后台下载的 Linux 3 与当前 API/sums 一致**（旧预期 `e00d…`/`1e25…`/`c3d0…` 已过时）；F-03 Linux pre-audit 由 verify 用**当前** sums 做；最终候选仍需重发一致集。**本地直连下载仍不可行 → 预审走 Lead 后台下载/verify 当前 sums；最终一致集需 CI/dev-latest 重发 + 审计。**（Lead/verify 记录；本评审无 gh 未独立核 API/dev-latest。）
  2. **dev-latest 非候选状态**：`release.yml` 静态核对**无 portable 上传行、无 provenance 步骤**（Windows job 上传 artifacts + SHA256SUMS；Linux job 上传 tar/deb/rpm + SHA256SUMS-linux）→ 与“dev-latest portable 仍 12-12 旧（旧 commit/旧许可）、release-provenance 未上传”一致（**未访问 GitHub dev-latest 实际内容**）。
  3. **F-04 未做**：clean Windows VM/Fedora-RHEL/干净 Linux VM/WSL clean/离线/升级-降级-回滚实跑未执行；本机安装实跑≠clean VM；`-nic none`/VM 非真机。
  4. F-05 `release.yml` 挂接未做；F-02 余项（断电/权限/离线/Linux/卸载器损坏/clean VM）；`e6456fa6` 后 `-Force` 先删后复制已在快照后 `7b038ba0`（F-02 471）事务化修复（未独立审；余项：硬断电/强杀无 journal、磁盘不足回滚未实测、Inno 卸载器损坏/离线/Linux/clean VM）；F-02 未全关。
- **C 版本漂移（IR-19）**：`git diff --stat 0c7224aa..HEAD -- crates Cargo.toml Cargo.lock targets dist .github/workflows/ci.yml` → **4 文件**：`crates/lanc/src/main.rs`（`8a7c77e5`，test-only `#[cfg(test)] mod find_tool_tests` 2 测试）、`dist/windows/install.ps1` + `install-upgrade-smoke.ps1`（`e6456fa6`）、`.github/workflows/ci.yml`（`35110f54`+`8a7c77e5`）。`release-candidate-assets` §1 “与当前 main（`c8f525e5`）无差异”仅在写时成立，**现已过期**。
  - 若候选 C 冻结在 `0c7224aa`：**不含** Linux 测试修复（`find_tool_tests` 2 项仍会失败 → Linux full 不可能绿）与 F-02 470（损坏 manifest fail-closed）；候选 C 需 > `8a7c77e5`（且含 7th run 后剩余修复）。
  - 若候选 C 取新 commit：**F-03 资产/Strict/provenance 与 F-01 证据须按新 C 重建/重审**（当前 dist/out 与审计绑定 C=`0c7224aa`；且 `8a7c77e5` 改 crates 测试、`e6456fa6` 改安装器输入）。
- **无发布/无候选 C 声明**：`is_release=false`、`is_signed=false`（D48）；本资产集不是发布；候选 C 冻结/证据重生成/R-09/L2 未完成。

---

## 3. IR-07 / F-01 最小关闭条件（不代签；交 Lead/用户定范围）

**现状**：F-01 `0ad68c9d`（sbom/rpm/夹具/stage MITNC）已多轮独立核对；F-03 本地 Windows 4 资产 + stage Strict OK（本评审独立复跑）；Linux 3 资产未本地 Strict；dev-latest portable 旧 + provenance 未上传；F-04 未做；候选 C 冻结/复评未做。Lead：F-01 仍 `FIXED_AWAITING_REVIEW`；默认等 F-03+Strict；不代签。

**F-01 的本质**：发布面（候选资产 + 本地 stage + 发布渠道）的 **LICENSE/SBOM 元数据统一 MITNC-1.0 且与候选 commit 绑定**；不是 clean-VM/安装行为本身（那是 F-03/F-04/IR-06）。

**D107 决策（Lead 2026-12-22 19:45，`42c45a33`；19 §4.30）**：候选 C 必须是一套**一致的 CI/dev-latest 发布集**：同 C 的 Windows full/portable/Inno + Linux tar/deb/rpm + `SHA256SUMS` + `release-provenance.json`；本地 Windows 重建 + stage 仅 **pre-audit**（F-03 本地 Strict 通过）；**不得把本地 Windows 集与 CI Linux 集混用**（同一 C 的本地/CI Windows 构建不同，candidate 只能取一套——取 CI/dev-latest 重发集）；**dev-latest 当前不合格**（portable 旧 12-12、provenance 缺、与本地重建 hash/size 不同）→ F-05/CI 重发；F-03 Linux 3 资产 Lead 后台代理下载（~1h，仅预审）；F-04 用一致集待做。**F-01 保持 `FIXED_AWAITING_REVIEW`/OPEN。** 本评审按 D107 复核：本地 Windows 4+stage 的 Strict 通过**只能作为 pre-audit 证据**，不能单独满足 F-03/F-01；F-01 关闭须以 D107 一致集为准。
**19:51/19:5x Lead 补充（dev-latest 部分更新 + Linux 3 下载完成）**：dev-latest 于 19:43/19:48 更新——Linux 3 新 digest（rpm `bc9c9196…`/tar `44352886…`/deb `45fa32cf…`）+ 新 `SHA256SUMS-linux`（`d2e636c6…`）；Windows full 新 `17c79c2a…`（153,457,029B）、Inno 新 `b1f9177e…`（89,787,193B）；**portable 仍 12-12 旧 `baee3aba…`、仍无 provenance → 仍非一致集**；**Lead 后台下载完成（`56cf527a`）**：Linux 3 在 `Man大文件\f03-linux-0c7224aa`（与**当前** API/sums 一致；旧预期 `e00d…`/`1e25…`/`c3d0…` 已过时）；F-03 Linux **pre-audit 由 verify 用当前 sums 做（待完成；本评审不代做）**；**最终候选仍需重发一致集**（D107 不变）。**本地 Windows 4（full 149,973,531/Inno 89,712,234）与 dev-latest Windows（153,457,029/89,787,193）hash/size 不同 → 实证 D107：同 C 本地/CI Windows 构建不同，不得混用。**

**最小关闭证据（按 D107；不代签）**：
1. **已满足（pre-audit 层）**：F-01 修复提交 `0ad68c9d`；本地 Windows 4 资产 + stage 的 `install-verify-artifacts -Strict` findings=0、license/SBOM/commit/sums 一致（本评审独立复跑；D107 下仅 pre-audit）；provenance `sums_ok`、`is_release=false`；独立复评（本评审已做）。
2. **一致集（D107 必需）**：候选 C 必须是**同一 C 的 CI/dev-latest 发布集**（Windows full/portable/Inno + Linux tar/deb/rpm + 两 sums + `release-provenance.json`）；**本地 Windows 重建（C=`0c7224aa`）与 CI Linux 集（run 502@C）不得混用**（本地/CI Windows 构建不同）；当前本地 Windows 4+stage Strict 仅 pre-audit，**不能单独满足 F-03/F-01**。
3. **F-03 Linux 3 资产**：在 D107 下是候选集/F-03/F-01 的组成部分（不能只关 Windows 子集）；本地直连下载 **BLOCKED**（~2.08MB/min→476MB 约 3.6–3.8h；`4d3d0af0`）；**Lead 后台下载已完成（`56cf527a`）→ `Man大文件\f03-linux-0c7224aa`（rpm `bc9c9196…`/tar `44352886…`/deb `45fa32cf…`；与当前 API/sums 一致；旧预期过时）**；verify **pre-audit 用当前 sums 待完成**；需完成 LICENSE/SBOM/manifest commit + 哈希/`SHA256SUMS-linux` 核对与本地/解包审计（或 CI artifact/可读日志/独立核验）；否则候选集元数据只覆盖 Windows。
4. **dev-latest（D107 必需）**：dev-latest 当前不合格（portable 旧 12-12、provenance 缺、与本地重建 hash/size 不同）；**须 F-05/CI 重发一致集**（`release.yml` 上传 portable + provenance 挂接）并更新 dev-latest；在此之前 dev-latest 不得作候选证据/发布面。
5. **F-04 是否必需**：**不是 F-01 许可/SBOM 元数据一致性的单独必要条件**（clean VM 安装/升级/回滚/离线 = F-03 全关/F-04/IR-06 证据）；但 D107 下 F-04 须**用一致集**实跑（VM 标 VM；真机/物理 ENV_BLOCKED），F-04 未做阻碍 F-03 全关/候选 C 就绪；不得把本机安装实跑当 clean VM。
6. **候选 C 绑定（IR-19）**：C 须 > `a7ae78bf`（含 `8a7c77e5` Linux 测试修、`e6456fa6`/`7b038ba0` F-02 470/471、`a7ae78bf` 余 3 修复）；若 C 取新 commit，**F-03/F-01/F-05 一致集与证据须按新 C 重建/重审**；F-01 关闭记录须写清 **C + 一致集（CI/dev-latest 重发）+ 审计 JSON/哈希 + 独立复评**。
7. **建议（不代签）**：D107 已否决“本地 Windows 单独关闭”的路线；**F-01 保持 `FIXED_AWAITING_REVIEW`**，待：① C 选定且含 Linux 修复；② 同 C 一致 CI/dev-latest 发布集重建（含 Linux 3 + portable + provenance/F-05）并审计；③ F-03 Linux 3 预审/解包/Strict（Lead 后台下载后）；④ 独立复评 + Lead 签核。F-04 用一致集另做（不阻塞 F-01 元数据条件，但阻塞 F-03 全关/候选 C）。**本评审不代签范围；P0 不 waiver；不写“F-03 已全关/F-01 已自动关闭”。**

---

## 4. IR-15 / Linux full 第 6 跑与 `8a7c77e5`

- **第 6 跑** `51041842451`（head `35110f54`，含 `set +e`/`--no-run`/注解）：preflight 通过；`cargo test --workspace --no-run` **通过**（Linux 编译/链接 OK）；`cargo test --workspace` **exit 101**；**注解生效**（与第 2–4 跑仅 exit 101 不同）。
- **首因（主线回填/verify 记录；本评审未读 GHA 日志）**：`find_tool_tests::{d53_search_dirs_order…, d53_exe_relative_dir…}` FAILED（`main.rs:2415/2445`：硬编码 `C:\` 在 Unix `parent()` 为空）；token 显示失败二进制含 `-p manc --test audit`、`-p lanc --test const_eval_float_cast`、`-p lanc --test checks`。
- **`8a7c77e5` 范围（本评审只读核对）**：
  - `crates/lanc/src/main.rs`：仅 `#[cfg(test)] mod find_tool_tests` 内 2 个测试改为平台无关 `PathBuf`（`llvm-private`/`man-home`/`pkg.join("bin")`/`man.join("bin")`）；无产品代码/无测试数变化（Windows 1749 不变；提交信息称本机 `cargo test -p lanc --bin lanc find_tool_tests` 5 passed——本评审未跑 cargo）。**test-only 成立**。
  - `.github/workflows/ci.yml`：失败注解升级（summary exit+failed_tests+binaries；FAILNAMES 截 900；≤7 对 PANIC；≤9 条）。
- **余 3 失败修复（快照后 `a7ae78bf`，19:46；本评审未独立审）**：main.rs 宿主 ELF 链接补 `-lm`（frem→fmod；const_eval_float_cast）、manc audit 不可写输出路径按平台（Windows `Z:\` vs Unix `/no-such-drive-manc/out`）、checks 删 host 用例按平台 host triple、CI FAILNAMES 精确匹配；主线称修余 3；**未独立核**。
- **仍未绿/未做**：`a7ae78bf` 后**尚无新 run/第 7 跑结果**（第 6 跑为 35110f54；`a7ae78bf` 未验证）；**第 7 跑待回填**；skip/覆盖审计未做（需 `linux-full-test.log`；无 gh/token/artifact）；WSL Ubuntu 26.04 工具链未就绪（Rust/clang/lld/QEMU 安装中/未成；Lead 暂不重装/换镜像；verify diag 脚本 WIP）；`linux-full` 观察期 `continue-on-error`；**不计 GAP-25/L-01/1.0**。
- **IR-15 状态**：**仍 OPEN**（诊断链缺陷已修并验证：根因确认+注解生效+2 测试修复；但 Linux full 未绿、3 二进制未定位、第 7 跑/跳过审计/观察期退出未完成）。**IR-05 仍 OPEN**。
- **记录不一致（小）**：`status/manifest.json` 仍为 commit `027fb10f`/runs 1–4/updated 18:37；`22` GAP-07 仍旧；台账 R6 未回填；第 5 跑未单列（已读记录 1–4、6）；→ IR-12。

---

## 5. readiness p7 / EV p7（verify `d01c06ba`；快照 head `cbd5d1b1` dirty 13）

- **readiness p7**：`EVIDENCE_PRESENT 1 / PARTIAL 21 / MISSING 2 / ENV_BLOCKED 4 / BLOCKED 1 / DEFECT 2`；`ready=false`；`open_p0=[GAP-25,GAP-07,GAP-03]`；`license_sbom.mismatch=False`；`release_gate_ready=false`。
  - EVIDENCE：REL-01；PARTIAL：GL09-01..11、GL10-S1..S5、GL11D-05/07/08、REL-02/REL-03；DEFECT：**GL11D-06（证据漂移）、REL-06（元数据漂移）**；MISSING：**REL-04（离线/回滚类 smoke）、REL-07**；ENV_BLOCKED：**GL11D-01/02/03、REL-05**；BLOCKED：GL11D-04。
  - 较 p6：DEFECT 4→2（GL10-S4、REL-02 → PARTIAL；REL-01 → EVIDENCE_PRESENT）。
- **EV p7**：14 项 **stale 11 / ok 1（EV-ARTIFACTS）/ missing 2（EV-H3-OVERNIGHT、EV-SBOM-LICENSE）/ drift 8**；stale：conformance、realbench×2、H3×2、H2、elf-repro、linux-audit、counts、manifest、verify-audit；drift 8 为旧报告/commit/manifest；M-01 未做。
- **p8/后续**：verify `verify-evidence-package-index`/`parallel-verify-requests-p5`（19:47）记录 **readiness p8（HEAD `a7ae78bf`）**：计数同 p7（**1/21/2/4/1/2**；REL-02 PARTIAL 增 D107 口径 + Linux 预审/最终重发一致集 + dev-latest 不合格）；EV 仍 p7（**11 stale/1 ok/2 missing/8 drift**；p8 未另见 EV 更新）；`56cf527a` 记录 Linux 3 下载完成/当前 sums/旧 sums 过时（本评审读记录；无 gh 未独立核 API）。**本评审独立核对**：readiness/EV 为 verify 产物（本评审读取；未重跑 readiness/regen 脚本；P5/P4 时点核对过同类计数；p7 头 `cbd5d1b1` dirty 13，当前 HEAD `03f734e6` 且仍有 WIP，非候选 C 干净树）。F-03 本地 Windows 审计使 REL-02 降为 PARTIAL/REL-01 EVIDENCE 与事实一致（仍不等于 F-04/clean VM/全量 Strict）。
- **IR-04/IR-10/IR-11/IR-12**：EV 仍 11 stale/2 missing/8 drift；R-06 CI 实跑/原始门日志仍待回填；manifest/22 旧；**PARTIAL**。

---

## 6. GAP-33 / IR-17 / IR-16 / IR-13 / D0.8

- **GAP-33（IR-17 → CLOSED_BY_REVIEW，P2）**：`22` L74 GAP-33 含 **F1/F2/F4/F8/F10（`mod` 整体未实现；07 §3.2/OQ-25；E-PARSE-ITEM）**；F9 教程已修；F3→GL-04f、F5 已文档化、F6/F7 正面；**非 Gate-L 阻塞**；路由文档 `gl-06-d0-findings-routing` 已更新（F1/F2/F4/F8/F10→GAP-33；F9 已修；Lead 决定记录）；`4ae932a4` 加 F10；**不改行为**；待 D1/设计决策（非本 IR 关闭条件）。本评审核对 22 行/路由/`F9` 已修/`F10` 登记；**IR-17 关闭**（登记/路由完成）；如 GAP-33 被移除或与 22/路由不一致即重开。
- **IR-16 → FIXED_AWAITING_REVIEW（P2）**：已对齐——`AGENTS` 环境条（VM/GHA 部分、标虚拟、待实跑；WSL 非 clean OS；真机/物理 UEFI/板卡/NPU/arm64/物理 air-gap ENV_BLOCKED）、`env-audit` §6、`17` #3（LICENSE=MITNC-1.0；Linux full 观察期）与 L807、`release-notes` L32/33/34/58、`HANDOFF`、`verify` p6/p7 分层记录。**残余**：① probe JSON 仍失真（`verify-vm-whpx-probe-2026-12-22-postwsl.json`：`parsed.net_interfaces=[]`、`root_entries` 带 ANSI；transcript 权威；脚本注释称 strip ANSI 但未生效）；② readiness p7 `ENV_BLOCKED` 仍列 GL11D-01/02/03、REL-05，未按“VM 部分/待实跑”分层（verify 下一步写“readiness ENV_BLOCKED 分层”）；③ `17` L277 L7p 旧行（历史矩阵 2026-12-16 等）；④ `release-notes` L69 仍写“无自动化回滚/降级脚本与演练（R-11/F-02 待做）”（F-02 有回滚 smoke 但无发布回滚演练；措辞需精确）；⑤ VM/GHA 实跑未做（属 IR-06/F-04，不是 IR-16 文案）。→ 待 residual 处理 + P4/P5 复评后关闭；不写 VM=real/clean full。
- **IR-13（保持 CLOSED，P7 增量已核）**：桌面 HTML **307,605 B / `c32f8156…` @18:59:01**；从 `71e69cb9`（=P8；md 最新提交 `339f4383`）取教程 md 临时重建 → **307,605/`c32f8156…` = 桌面 → MATCH**；八期未改 HTML（P8 `71e69cb9`）；QEMU 8/8、D0.8 18/91/5,355 已核；GL-05/06 仍未完成（≠关闭）。
- **D0.8/GL-06**：静态 **18 文件/5,355 行/91 `#[test]`** 与证据一致；`docs/l7/dogfood-report.md` 明示 GL-06 未完成（缺文件 I/O/LSP stdio/双端/性能内存/DAP/最终报告等）；**不宣称 GL-06 完成/≥5k 达标**；F9/F10 已路由（F9 修/F10 GAP-33）。
- **IR-14**：HANDOFF **37 行/4,243 字符/1 个 H1**；无旧副本；保持 CLOSED（P2）；再追加旧副本即重开。
- **F-02 `e6456fa6`**：install-manifest 损坏 fail-closed + 部分旧安装卸载；smoke 4g/步骤5；旧安装器 FAILED；**`-Force` 仍先删旧再复制（复制期事务回滚未做）**；F-03 Linux 下载超时放弃；F-02 余项仍在；**IR-03 OPEN**；后续 WIP（install.ps1/upgrade-smoke 再改）未提交/未审。

---

## 7. 新增发现（P4）

### IR-18 [P2] F-03 余项/发布面新旧混用：Linux 3 资产未本地 Strict；dev-latest portable 仍旧 + provenance 未上传
- **事实**：本地候选 Windows 4 资产 + stage Strict OK（本评审独立）；**Linux 3 资产**已由 Lead 后台下载到 `Man大文件\f03-linux-0c7224aa`（`56cf527a`；与当前 dev-latest API/sums 一致；旧预期过时），但 **verify pre-audit 待完成/本地全量 Strict 未做**；**dev-latest 19:43/19:48 已部分更新**（Linux 3 新 digest + 新 sums-linux；Windows full/Inno 新 hash/大小），但 **portable 仍 12-12 旧 `baee3aba…`、无 provenance → 仍非一致集**；本地 Windows 4 与 dev-latest Windows 构建 hash/size 不同（D107 不得混用）；`release.yml` 静态无 portable 上传/无 provenance 步骤（F-05 hook 未做）；F-04 未做。
- **影响**：F-03 不能全关；F-01 发布面一致性未闭环（旧 portable 仍带旧 MIT 元数据/不一致集）；候选 C 资产集不完整；若用户此刻下载 dev-latest portable 会拿到旧资产；不构成发布/Gate-L 通过。
- **关闭条件**：Linux 3 资产本地化/解包/Strict 核对（或明确候选集范围排除并记录）；dev-latest 更新（portable 上传 + provenance 挂接，F-05）或明确旧资产非候选/下架说明；F-04 按环境回填；候选 C 冻结时重建/审计绑定；独立复评。
- **Owner**：修复（F-03/F-05 余项）+ Lead/verify（CI release.yml 改动）+ 主线/用户（决策）。**关联**：IR-07/IR-08/IR-10/F-03/F-04/F-05。

### IR-19 [P2] 候选 C/资产版本漂移：C=`0c7224aa` 之后已有改动构建/安装输入的提交；`release-candidate-assets` “与当前 main 无差异”已过期
- **事实**：`git diff --stat 0c7224aa..HEAD -- crates Cargo.toml Cargo.lock targets dist .github/workflows/ci.yml` → 4+ 文件（`crates/lanc/src/main.rs` `8a7c77e5` test-only + `a7ae78bf` Linux 余 3；`dist/windows/install.ps1`+`install-upgrade-smoke.ps1` `e6456fa6`/`7b038ba0`；`.github/workflows/ci.yml` `35110f54`+`8a7c77e5`+`a7ae78bf`）；`release-candidate-assets` §1 写“与当前 main（`c8f525e5`）无差异”（写时成立；现 HEAD `a7ae78bf` 已变）。**dev-latest 19:43/19:48 更新后 Windows full/Inno 新 hash/size 与本地重建不同（153,457,029/89,787,193 vs 149,973,531/89,712,234）→ 本地与 CI 构建不一致、D107 不得混用。**
- **影响**：① 若候选 C 冻结在 `0c7224aa`：不含 Linux 测试修复（`find_tool_tests` 2 项必失败 → Linux full 不可绿）与 F-02 470（损坏 manifest fail-closed）；② 若候选 C 取新 commit：`dist/out` 资产/Strict/provenance/F-01 证据（当前绑定 `0c7224aa`）须在新 C 重建/重审；③ 候选 C 标识/证据绑定不一致风险；不构成发布/Gate-L 通过。
- **关闭条件**：Lead 明确候选 C（含 7th run 剩余 Linux 修复/F-02 等）；F-03/F-05/F-01 证据与审计在新 C 重建/复核并记录 C；`release-candidate-assets`/路由/矩阵更新；候选 C 冻结时以 C 为唯一基准。
- **Owner**：Lead（C 选择/冻结）+ 修复/主线（资产重建）+ verify（审计）+ 独立评审（复评）。**关联**：IR-07/IR-08/F-03/F-01/候选 C。

---

## 8. IR 矩阵变化（P4）

| IR | 严重度 | task-15 后 | P4 | 依据 |
|---|---|---|---|---|
| IR-01/02/03 | P0 | OPEN | **OPEN** | 无 Gate-L/P0 关闭变化；p7 open_p0 3、ready=false；29/29 executed=0；F-02 局部 |
| IR-04 | P1 | PARTIAL | **PARTIAL** | EV p7 11 stale/1 ok/2 missing/8 drift；M-01 未做；原日志未归档 |
| IR-05 | P1 | OPEN | **OPEN** | 第 6 跑 exit 101；8a7c77e5 修 2 测试；a7ae78bf 修余 3（快照后，未审/未跑）；7th 待；skip 审计未做；观察期 |
| IR-06 | P1 | OPEN（VM 部分 vs 真机） | **OPEN** | WHPX 37.0s postWSL；WSL Ubuntu 26.04 工具链未成；clean VM/Fedora/离线/回滚未跑；真机/物理 ENV_BLOCKED；readiness ENV 4 |
| IR-07 | P1 | FIXED_AWAITING_REVIEW | **FIXED_AWAITING_REVIEW** | F-01 `0ad68c9d` + F-03 本地 Windows/stage Strict 已核（D107 下仅 pre-audit）；D107：F-01 待一致 CI/dev-latest 集 + F-05 重发 + Linux 3 预审 + 独立复评；**未关闭**；不代签 |
| IR-08 | P1 | OPEN | **OPEN**（F-03 Windows 子集 pre-audit 通过） | D107 一致 CI/dev-latest 集未成；Linux 3 未 Strict（下载 BLOCKED，Lead 后台代理 ~1h）；dev-latest 不合格/provenance 缺；F-04/F-05/F-02 余项；IR-18/19 |
| IR-09 | P1 | PARTIAL | **PARTIAL** | P4 targeted；L2；无候选 C 复评/L3；R-09/GAP-31 未签；L3 用户定 |
| IR-10 | P2 | PARTIAL | **PARTIAL** | F-03 本地审计补齐；R-06 CI/原始门日志/失败 artifact 仍待；dev-latest 未验（无 gh）；F-05 hook |
| IR-11 | P2 | PARTIAL | **PARTIAL** | 18/BI/R-06 落盘不变；R-06 CI 实跑回填待；R-03/BI 单一源；注解链 35110f54/8a7c77e5 修复已由第 6 跑验证（未读日志） |
| IR-12 | P2 | PARTIAL | **PARTIAL** | 17 #3/L807/release notes L33 已清；仍陈旧：manifest commit 027fb10f/runs 1–4/gate_l 2530/open_p1 22、22 GAP-07（无 R13/32 位旧表）、GAP-31 ⬜、17 L277、RN L69、历史标签；HANDOFF 单份 |
| IR-13 | P2 | CLOSED | **CLOSED** | P7 HTML 307,605/`c32f8156…` = committed-md 重建；P8 未改；GL-05/06 未完成 |
| IR-14 | P2 | CLOSED | **CLOSED** | HANDOFF 37 行/4,243 字符/1 H1；无旧副本 |
| IR-15 | P1 | OPEN | **OPEN**（根因确认/注解修复/2 测试修；余 3 已修于 a7ae78bf 但未跑；第 7 跑+skip 待） | 35110f54 修复 -e；第 6 跑注解生效；8a7c77e5 test-only 修 2 测试；a7ae78bf 修余 3（未独立审/未跑）；未绿；不计通过 |
| IR-16 | P2 | OPEN | **FIXED_AWAITING_REVIEW** | 文案对齐（AGENTS/env §6/17/RN/HANDOFF）；残余 probe JSON/probe parser、readiness ENV 分层、17 L277、RN L69 |
| IR-17 | P2 | OPEN | **CLOSED_BY_REVIEW** | GAP-33 F1/F2/F4/F8/F10 已登记；F9 修；路由更新；非 Gate-L；不改行为 |
| **IR-18** | P2（新） | — | **OPEN** | F-03 余项/发布面不一致：D107 一致 CI/dev-latest 集；dev-latest 19:43/19:48 已部分更新（Linux 3 新 digest + Windows full/Inno 新 hash），但 **portable 仍旧 12-12/无 provenance → 仍非一致集**；Linux 3 已下载 `Man大文件\f03-linux-0c7224aa`（与当前 sums 一致；旧预期过时）→ verify pre-audit 待；最终候选仍需重发一致集；F-04 用一致集待做 |
| **IR-19** | P2（新） | — | **OPEN** | 候选 C/资产版本漂移：C=`0c7224aa` 后 4+ 输入文件变更（8a7c77e5/e6456fa6/7b038ba0/a7ae78bf/ci）；D107 一致集；本地 Windows 4 与 dev-latest Windows full/Inno hash/size 不同（不得混用）；C 须 >a7ae78bf；最终一致集须重发/重建 |

- **计数**：`CLOSED_BY_REVIEW`=3（IR-13/14/17，均 P2）；**首期 13 项仅 IR-13 关闭；P0/P1 0 项关闭**；未关闭 16 项。

---

## 9. 候选 C 准备（P4 更新；仍不宣告；详见 `independent-review-candidate-c-readiness-2026-12-22.md` §6）

- **新进展**：F-03 本地 Windows 4+stage Strict OK（独立复核；D107 下仅 pre-audit）；dev-latest 19:43/19:48 部分更新（Linux 3 新 digest + Windows full/Inno 新 hash；portable 仍旧/无 provenance；仍非一致集）；Linux 3 已下载 `Man大文件\f03-linux-0c7224aa`（当前 sums 一致；verify pre-audit 待）；WHPX/TCG 探针；WSL Ubuntu 26.04 初始化；ready p7/p8（1/21/2/4/1/2）；EV-ARTIFACTS ok（其余 11 stale/2 missing/8 drift）；GAP-33 登记；HTML 307,605 核；F-02 470/471（471 未审）；Linux 根因/注解/2 测试修 + `a7ae78bf` 余 3（未审/未跑）；6th run 注解可用；**D107**。
- **仍阻塞候选 C**：① P0 GAP-03/07/25 + 29/29 FI；② Linux full 未绿（`a7ae78bf` 修余 3 未审/未跑；7th/new run 待 + skip 审计 + 观察期退出）；③ D107 一致 CI/dev-latest 集：Linux 3 资产预审（Lead 后台下载 ~1h）、dev-latest 不合格→F-05/CI 重发、F-04 用一致集、F-05 hook；④ **候选 C 版本漂移（IR-19）**：C 需 > `a7ae78bf`（含 `8a7c77e5`/`e6456fa6`），F-03/F-01/F-05 证据须按最终 C 重建；⑤ EV：11 stale/2 missing/8 drift；M-01 未做；⑥ R-06 CI 实跑/日志/原始门日志归档；⑦ 状态刷新：manifest/22/17 L277/RN L69/HANDOFF/历史标签；⑧ IR-07 关闭（D107 一致集+复评）、IR-18/19 关闭；⑨ R-09/GAP-31 签核；L2/L3 定级；候选 C 冻结+证据包+复评；⑩ 1.0 NPU GAP-32a 模拟基线（不属 Gate-L；无实现；1.0 未完成）、GAP-32b 用户确认无卡延后；真机/物理仍 ENV_BLOCKED。

---

## 10. 待 Lead/用户决策（P4）

1. **F-01 关闭范围**（§3）：**D107 已定**——候选 C = 一致 CI/dev-latest 发布集；本地 Windows 重建仅 pre-audit、不得与 CI Linux 混用；dev-latest 当前不合格须 F-05/CI 重发；F-01 保持 `FIXED_AWAITING_REVIEW`。待：C 选定（>8a7c77e5/e6456fa6）→ 同 C 一致集重建（含 Linux 3+portable+provenance）→ Linux 3 预审/Strict（Lead 后台下载 ~1h）→ 独立复评 + Lead 签核；F-04 用一致集另做（不单独阻塞 F-01 元数据）。本评审不代签。
2. **候选 C 选择（IR-19/D107）**：冻结在哪个 commit？须 > `a7ae78bf`（含 8a7c77e5/e6456fa6/余 3 修复）；若取新 C → F-03/F-01/F-05 一致集与证据按新 C 重建/重审；若 0c7224aa → Linux full 不可绿/F-02 470/471 缺失，不可取。
3. **Linux full**：`a7ae78bf` 后第 7/新 run 验证余 3 修复；skip 审计；观察期退出判据；WSL 工具链是否继续（Rust 安装慢；Lead 暂不重装）。
4. **F-03 余项/发布面（IR-18）**：Linux 3 资产下载/本地 Strict；`release.yml` portable 上传 + provenance 挂接（F-05）owner/批准；dev-latest 更新或下架/标注；F-04 环境（cloud image/Windows ISO/GHA）。
5. **IR-16 残余**：probe parser 修（JSON net/root ANSI）；readiness ENV_BLOCKED 分层；17 L277/RN L69 清理。
6. **IR-12**：manifest（commit/runs 5–7/F-03/8a7c77e5）、22 GAP-07/GAP-31、历史标签、HANDOFF 更新。
7. **R-06 CI/日志**：实跑回填、原始门日志归档、E-11 token/可读 artifact。
8. **L2/L3、R-09/GAP-31、候选 C 冻结/证据包/复评**；NPU GAP-32a（1.0 后续）/GAP-32b 延后；P0 不 waiver。

---

## 11. 在途/未覆盖/诚实声明

- **在途（未提交/未审）**：F-02 后续 WIP（install.ps1/install-upgrade-smoke.ps1）；verify WSL 脚本/untracked f03 JSONs；第 7 跑；Linux 资产下载；WSL 工具链安装；docs/主线后续。P4 快照 HEAD `03f734e6`；此后提交不纳入。
- **未覆盖**：cargo/check/全量门/QEMU/VM/构建/安装器/下载镜像；GHA 日志/artifact/dev-latest 实际内容（无 gh/token）；修复 AI 的安装/卸载实跑（本评审只读核对产物/审计/文档）；候选 C 冻结/全量复评；L3；真机/物理/多机；F-04 clean VM；NPU 实现。
- **不作为证据**：本机安装实跑（≠clean VM）；P7/在途 JSON 中未提交部分；Linux 6th 注解/根因（主线程回填，本评审未读 GHA 日志）；dev-latest 旧/provenance（静态+记录，未访问 GitHub）；夹具（≠真实 full）；QEMU/VM（≠真机）。
- **结论**：**Gate-L NOT PASSED；1.0 NOT COMPLETE；NOT READY TO RELEASE；P0 不得 waiver；L2 保持；候选 C 未冻结/未就绪；未宣告候选 C/Gate-L/发布。**

---

## 12. P4 提交后更新（`f32dc2ca`，20:03；**未独立审**；本评审提交 `88df7975` 后立即落盘）

- **Linux full 首绿（主线记录；本评审无 gh 未读 GHA 日志/artifact）**：`f32dc2ca`（B4-R6 收口）——**第 7 跑 `51049235501`（head `a7ae78bf`）linux-full 全步 success**（preflight、`--no-run`、`cargo test --workspace --no-fail-fast`、ignored（QEMU 全局地址 + H1 120）、Upload）；ci run 四 job（windows/ubuntu/ubuntu-arm/linux-full）全 success；release run `51049235290` success；**加 Skip/count audit notice 注解**（汇总 test result + 跳过行计数 + 跳过原因 top）。
- **manifest runs 现为 7 跑**：1–4 failure；`51041842451`/`35110f54` failure（此前称“第 6 跑”；按 manifest 实为第 5 跑）；**`51047261782`/`8a7c77e5` failure**（此前未回填，实为第 6 跑）；`51049235501`/`a7ae78bf` **success**（第 7 跑；与 `f32dc2ca` 一致）。**编号按 manifest/提交记录为准（本评审不纠结旧称）**；此前 P4 文中“第 6 跑 51041842451/第 7 跑待”为沿 Lead/task 输入的旧编号，以本节与 manifest 为准。
- **本机全量门（同 `a7ae78bf`）**：19:46:42–20:02:17（**935s**；1749 passed/0 failed/6 ignored/146 行；QUALITY GATE PASSED；EVIDENCE COUNTS OK；docs Step PASS：contract-all fail=0 warn=1 info=5、manual 26/26、tutorial PASS；QEMU smoke + H1 120；门后孤儿 0）；门期间 Lead `56cf527a` docs-only、crates/scripts/Cargo.* 零改动（**记录值；原始日志未归档；本评审未重跑**）。
- **状态同步**：manifest round `B4-R7/40`、commit `a7ae78bf`、`linux_full_ci.runs`=7、first_green/audit_step、updated 20:03:20；17/三环 R6 注；台账 R6；HANDOFF（R6 完成/首绿；R7 下一步）；待修 R7。**观察期未退出**：还需**连续第 2 绿 + Skip/count audit 核对（跳过仅 expected）+ 日志归档 + Lead/独立评审核对** → 才移除 `continue-on-error` 并计 L-01/M-03/IR-05；**GAP-25 其他项不因此关闭**；不写“Linux 全量通过”/不关闭 GAP-25；Linux ELF `-g` 复现/fmt/clippy/H2/H3 待。
- **对 IR/候选 C 的影响（未独立核；下一 delta/P5 复核）**：
  - **IR-05 仍 OPEN**（首绿≠观察期退出；需第 2 绿+skip 审计+日志+观察期退出+独立核）；**IR-15 仍 OPEN**（诊断缺陷已修/7th 绿+skip/count notice，但 skip 审计结果、日志归档、观察期退出未完成）。
  - **候选 C**：Linux full 首绿在 `a7ae78bf`——候选 C 须 **> `a7ae78bf` 且含 `f32dc2ca`（CI skip/count notice）**；还需**第 2 绿 + skip 审计 + 日志归档 + 观察期退出**；D107 一致集/CI 重发/F-05/portable+provenance 仍未成（`release.yml` 未改；R6 release run `51049235290` 后 dev-latest 是否再变**待 Lead/verify 确认**；portable/provenance 仍缺→仍非一致集）。
  - **IR-18/IR-19/F-01**：不因首绿关闭；F-01 仍 `FIXED_AWAITING_REVIEW`；IR-18 仍 OPEN（D107 一致集未成）；IR-19 仍 OPEN（C 须 > a7ae78bf + f32dc2ca；`release-candidate-assets` L12 仍写“与当前 main（`c8f525e5`）无差异”→ 仍过期）。
  - **`e9d21e87`（20:0x，fix 472 临时目录卫生 + F-03 按 D107 校正）**：快照后；`release-candidate-assets` 已加 D107 口径，但 L12 旧“无差异”仍在；临时目录卫生与 F-02/F-03 无关本 P4 结论；**未审**。
- **结论不变**：Gate-L NOT PASSED；1.0 未完成；NOT READY TO RELEASE；P0 不 waiver；L2；候选 C 未冻结/未就绪；**Linux 首绿/观察期/Skip 审计/一致集/证据/复评均未完成，不宣告候选 C/Gate-L/发布**。
- **`d8dcdd98`（verify P10，19:59；未独立审）**：**F-03 Linux 3 资产预审完成**（Lead 下载快照 `Man大文件\f03-linux-0c7224aa`：rpm 129,303,741B `bc9c9196…`；tar 174,033,158B `44352886…`；deb 172,845,304B `45fa32cf…`；`SHA256SUMS-linux` 291B `d2e636c6…`；下载 SHA256 = 当前 API digest = sums 逐行一致）——**但关键：下载快照为 `8a7c77e5`，不是 C=`0c7224aa`**（dev-latest 19:43/19:48 由 release run `51047261667`/head `8a7c77e5` 更新；tar/deb manifest commit=`8a7c77e5`；旧预期 `e00d…`/`1e25…`/`c3d0…` 与旧 sums `40c0a7c2` 作废）；干净预审目录 `install-verify-artifacts -ExpectCommit 8a7c77e5 -Strict` → **exit 0/OK/findings 0**；provenance exit 0（assets=4、sums_ok、unlisted=0、commit=`8a7c77e5`）；rpm 仅魔数/sums/API（无 rpm 工具）；Linux 内部 SBOM/许可未本地审计；**pre-audit only、非候选一致集/非 clean-VM**。dev-latest 仍不一致（Linux + Windows full `17c79c2a…`/Inno `b1f9177e…` = `8a7c77e5` run；portable 仍 12-12 `baee3aba…`；无 provenance；`SHA256SUMS` `416ca50c…` 混合；`a7ae78bf` release run `51049235290` 写稿时 in_progress → `f32dc2ca` 记 success）；**readiness p9**：计数同 p7/p8（1/21/2/4/1/2；REL-02 gaps 加 D107 + Linux 预审快照 8a7c77e5/非 C + dev-latest 不合格；DEFECT=GL11D-06/REL-06）；**最终一致集确定后需重新预审**。
  - **对 F-01/IR-18/IR-19**：Linux 预审在 `8a7c77e5` 通过、Windows 本地在 `0c7224aa`、dev-latest Windows full/Inno 在 `8a7c77e5`、portable 在 12-12 → **三个快照并存，D107 一致集远未成立**；F-01 仍 `FIXED_AWAITING_REVIEW`（不以 8a7c77e5 预审或 0c7224aa 本地 Windows 单独关闭）；候选 C 须选定（>a7ae78bf 含 f32dc2ca）后**同 C 重建全部资产 + Linux 预审/Strict + F-05/CI 重发（portable+provenance）+ 独立复评**；IR-18/IR-19 维持 OPEN。
  - **Lead 20:0x 最新收口（并入）**：`f32dc2ca` 的 release run `51049235290` success → **dev-latest 已更新为 `a7ae78bf` 资产**（Windows full/Inno + Linux 新；**portable 仍 12-12、无 provenance → 仍非一致集**）；`d8dcdd98` 的 `8a7c77e5` Linux 预审**仅 pre-audit**（快照已过期，最终一致集须在 C 重审）；**候选 C 须 >`a7ae78bf` 且含 `f32dc2ca`**；**F-05/CI `release.yml` 挂 portable + provenance 为头号卡点**；F-01 保持 OPEN；F-04 待；**待 F-05/候选 C 冻结再复评**；L2、P0 不 waiver、不宣告候选 C/Gate-L。
