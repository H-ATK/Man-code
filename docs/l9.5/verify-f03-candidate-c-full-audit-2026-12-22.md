# F-03 候选 C（`b1d569b8`）全量审计 —— verify-release（2026-12-22 22:3x；**F-01/F-03 保持 OPEN，不提前关**）

> 角色：并行 AI-2 `verify-release`（task-14 续）。Lead：**候选 C 已冻结 = `b1d569b8`**（run `51068716346` + 9 项一致集；HANDOFF §候选 C 冻结；`f2cc0638`）；independent task-19 候选 C 复评已启动；请继续 ① **F-03 在 C 上全量审计**；② **F-04** 待环境；③ dev-latest 若被后续 release 覆盖/移动→记录（C 固定 `b1d569b8`，不追移动集）；④ EV 重生成/readiness 对齐 C；⑤ 不改 CI/核心；不写通过；F-05/IR-21 关闭归 independent/Lead；**当前 B5-R1 `8e24c6b7` 是 post-C（QEMU CI Stage2 blocking），不混入 C**。
> 本文件：**只读审计**；9 项已在 `Man大文件\f05-devlatest-b1d569b8`（下载于 22:2x；不入库）；审计目录 `Man大文件\f05-devlatest-audit-b1d569b8`（8 资产+两 sums 硬链接）；未改 dist/CI/核心；未跑安装器/cargo。前置：`verify-f05-devlatest-audit-b1d569b8-2026-12-22.{md,json}`（F-05 独立审计 OK）、`verify-f03-local-preaudit-contamination-*`（本地 pre-audit 事件/恢复；IR-20 CLOSED）。

## 1. 候选 C 冻结绑定与资产集（9 项一致）

- **C = `b1d569b8`**（完整 `b1d569b8545131db54d76f730e8bdebe52209d3d08fdab420fbbbd1bc71a19b2`）：**> a7ae78bf**；含 f32dc2ca、404c0fe9、34ce4f98、9f5383d7、0e955da6、3b28db3e、a2443e97（F-05 hook）、b1d569b8；**不移动**；post-C B5-R1 `8e24c6b7`（ci.yml/check.ps1 QEMU Stage2）**不在 C 内**。
- **9 项一致集**（dev-latest；run `51068716346` success；13:24:24Z–13:39:59Z；**本线 22:30 复核 dev-latest 仍为 C 集（updated 13:39:53Z），未被 post-C release 覆盖**）：

| 资产 | 字节 | SHA256（API=下载=sums/provenance） |
|---|---|---|
| `man-lang_0.1.0_amd64.deb` | 172,845,354 | `9eeb81ae32eb8f2641f6eb06295a4a5c1c74faf9ffcc8a2608847b8ca415e970` |
| `man-lang-0.1.0-1.x86_64.rpm` | 129,310,021 | `e4415cf149784aad61b1d51985406ee539e66cdd518a21d5dfed0c0044395570` |
| `man-lang-0.1.0-linux-x86_64-full.tar.gz` | 174,031,668 | `802addbf63ab2b546c37c0415c432bb6ec214d0d6aa12503aa0e1e46812ce6f5` |
| `man-lang-0.1.0-x86_64-pc-windows-msvc-full.zip` | 153,457,027 | `71f1f384a3f57c84136a961aa988b96a479e99a8141e682f23caeeb2b213f8bf` |
| `man-lang-0.1.0-x86_64-pc-windows-msvc-portable.zip` | 1,839,485 | `cb3280e846754e7b4b6acce6f76defcfe920cada530f5dbe6158208db870cbae` |
| `ManLang-Setup-0.1.0-x64.exe` | 89,787,847 | `94a8c4802c83422a0600a7144f410e656295229a3ee8ce92e04df7da7b13fe99` |
| `SHA256SUMS`（5 行） | 514 | `15f87f0db24550850e3084844b933ede1f79b3c9cbda9ac45356905ecdeaf58c` |
| `SHA256SUMS-linux`（3 行） | 291 | `15cb9514d919532c39243b21de4f75ffab9315ecca43f8501a9df2633186a396` |
| `release-provenance.json` | 6,205 | `3ed9c0e042d87cabafd9fcbd1c17f97a36035e31942ccf59ef8cf1ef0eb906ae` |

- sums：`SHA256SUMS` = deb/rpm/full/portable 新/Inno（**不含 provenance**）；`SHA256SUMS-linux` = rpm/tar/deb；逐行 = API digest = 下载文件 hash = provenance entries；provenance 与仓库存档字节一致。
- **严格审计（F-03 核心）**：干净目录（8 资产+两 sums；不含 provenance）`install-verify-artifacts -ArtifactsDir <dir> -ExpectCommit b1d569b8 -Strict` → **exit 0 / OK / findings=0**；provenance regen exit 0（assets=8、sums_ok、unlisted=0）；provenance 字段：commit=C、run=51068716346、sums_ok=true、audit.findings=0/verdict OK、is_signed=false、is_release=false。

## 2. 内部原件核对（Windows/Linux；C 绑定）

- **Windows full zip**：strict 审计通过（manifest.commit=`b1d569b8`；LICENSE/SBOM=MITNC；forbidden 0；manifest files 448）。
- **Windows portable**：entries 7；manifest.commit=`b1d569b8`、kind portable-zip、llvm=unknown（slim 预期）；LICENSE=MITNC-1.0+NO CLAUDE；SBOM=LicenseRef-MITNC-1.0。
- **Linux tar.gz**：`manifest.json` commit=`b1d569b8`、llvm 23.1.7、host linux-x86_64、kind portable-tar-full；**LICENSE 在包内（MITNC-1.0 + NO CLAUDE，5,245B）**；**无 `sbom.spdx.json`**。
- **Linux deb**：`data.tar.gz` 的 `usr/lib/man-lang/manifest.json` commit=`b1d569b8`、llvm 23.1.7；**LICENSE 在 `usr/lib/man-lang/LICENSE` 与 `usr/share/man-lang/LICENSE`（MITNC-1.0 + NO CLAUDE，5,245B）**；**无 `sbom.spdx.json`**。
- **rpm**：魔数（rpm）/大小/sums/API/provenance 核对；**载荷未本地读**（无 rpm 工具；CI linux-full step 12 `rpm --root install/erase` + payload clean-env doctor/hello success 为间接证据）。
- **Inno Setup exe**：**内部未本地读**（CI windows-full step 9 `FULL Inno installer acceptance`（bundled LLVM/CRT + clean-PATH doctor/hello + zero-residue uninstall）+ step 10 clean-PATH sanity success；provenance digest/CI run 绑定为间接证据）。
- **Linux 内部 SBOM/许可限制（记录）**：Linux tar/deb/rpm **不含 SBOM**（tar/deb 列表核对无 `sbom.spdx.json`；rpm 载荷未读）；**LICENSE 有且为 MITNC-1.0**（tar/deb 已读）；`install-verify-artifacts` 对 Linux 资产只查 `SHA256SUMS-linux`/魔数/大小，**不查 Linux 内部 SBOM/许可**；SBOM 证据仅 Windows zip 与 provenance/evidence。→ 记为 **F-03/F-04 限制项**（是否需 Linux 包内 SBOM 由 Lead/independent 定；不阻塞 strict=0 事实，但不得写"Linux SBOM 已验"）。

## 3. F-04 部分证据（C；GHA clean-runner 脚本化；**virtual/online；非 clean VM 交互/非离线/非真机**）

- **GHA clean-runner 在 C 实跑（run 51068716346；GitHub-hosted VMs；只读 Job 步骤结论/check-runs；日志 401 不可读）**：
  - **windows-full**：step 9 **FULL Inno installer acceptance**（bundled LLVM/CRT + clean-PATH doctor/hello + zero-residue uninstall）success；step 10 clean-PATH sanity（doctor 0/0 + bundled LLVM + commit + hello build/run）success；
  - **linux-full**：step 8 full package sanity（doctor 0 errors + LLVM 23.1.7，无系统 LLVM）success；step 10 **deb install + clean-env doctor/hello + uninstall** success；step 12 **rpm payload extract + clean-env doctor/hello + rpm --root install/erase** success。
  - → **IR-16 口径下可作为 clean-runner/VM 部分证据（标虚拟、脚本化、在线；GHA runner 为 GitHub-hosted VM）**。
- **F-04 仍未做（不关）**：**交互 UAC/双击安装**（GHA 仅脚本化）；**持久干净 Windows VM**（需 ISO/许可）；**干净 glibc Linux VM**（cloud image 需用户批准；Alpine 探针 musl 非 glibc）；**升级/降级/回滚在 GHA clean-runner/clean VM 的 C 实跑**（F-02 两片为本机夹具 PASS；C release run 未跑升级/回滚）；**离线/air-gap**（VM `-nic none` 仅 VM 层隔离；离线 smoke 未跑）；**Fedora/RHEL 真镜像**；**Windows arm64**；**target 包 §18.4b**；**物理 UEFI/真机**（ENV_BLOCKED）。
- 环境待用户/Lead：Windows ISO/许可、glibc cloud image（下载需批准）；GHA clean-runner 脚本化升级/回滚 smoke 可另加 CI 步骤（.github 属主线/Lead，本线不改 CI）；WSL Rust 未成（不重装）。

## 4. dev-latest 移动记录 & C 固定

- **22:30 复核**：dev-latest 仍为 C 9 资产（updated 13:39:53Z；digests 同上）；release runs 最新为 `51068716346` success（无新 release 覆盖）；post-C `8e24c6b7`（B5-R1 QEMU Stage2；ci.yml/check.ps1）**未触发 release/未进 C**。
- **记录口径**：**C 固定 `b1d569b8`；后续 release 若覆盖 dev-latest（post-C 构建），本审计仍以 C 的 9 项摘要（上表）为准，不追移动集**；若需复核 C 资产，按摘要与 `SHA256SUMS` 核对（本次已全部下载至 `Man大文件\f05-devlatest-b1d569b8`）；后续 dev-latest 移动不影响 C 冻结，但**不得把 post-C 资产混入 C 证据**。

## 5. 状态（不提前关）

- **F-03**：**在 C 上全量审计完成（verify 侧）**：9 资产一致 @C、strict findings=0、provenance 字段符合、Windows 4 + Linux 3 + 两 sums + provenance 核对；**F-03 保持 OPEN**（F-01 关闭条件 + independent/Lead 复评 + F-04 + Linux SBOM 限制/Inno-rpm 内部未读由 Lead/independent 评定；本线不自行关闭）。
- **F-01**：保持 `FIXED_AWAITING_REVIEW`/OPEN（C 冻结 + F-03 在 C 审计完成 + strict=0 为输入；关闭由 Lead/independent 结合 task-19）。
- **F-05/IR-21**：F-05 独立审计 OK（证据就绪）；关闭归 independent/Lead（task-19）。
- **IR-05/IR-15**：`FIXED_AWAITING_REVIEW`（C 绑定已完成；待独立签核/限制接受）；**IR-20 CLOSED**；**GAP-25 不整体关闭**；**不写通过/不宣称 Gate-L/Linux full 通过/1.0/发布/真机/clean-VM**。
- **EV/readiness**：`verify-candidate-c-ev-alignment-2026-12-22.md`（EV p9：candidate=C；stale 9/ok 3/missing 2/drift 6；M-01 证据树 34ce4f98 与 C 的 crates/Cargo/targets 零差异 → 树等价；commit 绑定/M-01 是否在 C 重生成由 Lead/independent/主线定）；readiness p17 对齐 C（REL-02=EVIDENCE_PRESENT；GL10-S4/GL11D-07/GL11D-08=PARTIAL；REL-01=EVIDENCE_PRESENT；DEFECT=GL11D-06、REL-06）。

## 7. 夜间更新（22:5x–23:xx；用户授权/Lead 批准：EV 在 C 重生成、云镜像、F-04 clean Linux VM；修复 AI 暂停）

- **Lead/用户授权**（22:5x）：用户“都允许，后面自行做决定；解决不了先搁置明早”；云镜像下载批准（Debian/Ubuntu/Fedora/Rocky；`Man大文件`；clean Linux VM）；Windows 交互 clean VM 无 ISO/许可 → 不伪造/不下载盗版，留明早/用户；**修复 AI 暂停**（发现真实缺陷只读取证并报 Lead，不自行改 dist/代码/CI；候选 C 固定 b1d569b8，不静默改，post-C 修复由 Lead 决定 C+1）。
- **IR-22/IR-23（independent P6 新增）**：IR-22=审计深度/自洽（本审计为 self-consistency 只读；不证明构建来源/clean VM/rpm-Inno 内部）；IR-23=post-C 范围：**B5-R1 `8e24c6b7`（QEMU Stage2）与 B5-R2 `8367cf96`（GAP-03 P0；crates 改动；测试 1749→1750；门 1750/0/6/146/821.8s）均不入 C**；C 仍 1749/6/146；HEAD（post-C）与 C 的 crates 差异非空（l-hir/l-mir/method_receiver）→ 证据/审计需在 C 树或树等价；本线 C worktree 只读重跑 linux-host-audit（git_head=`b1d569b8`）。
- **EV 在 C 重生成（`verify-evidence-regen-plan-2026-12-22-p11.json`；candidate=C；HEAD beeeb604）**：**items=14 stale 7 / ok 6 / missing 1 / drift 5**；ok 6=EV-H3-SOAK-1/2、EV-LINUX-AUDIT（C worktree 重跑，git_head=C）、EV-ARTIFACTS（C 9 项审计）、EV-SBOM-LICENSE（C SBOM/许可审计）、EV-VERIFY-AUDIT（readiness canonical 对齐 C）；stale 7=EV-CONFORMANCE、EV-REALBENCH-DEBUG/RELEASE、EV-H2-NIGHTLY、EV-ELF-REPRO、EV-COUNTS、EV-MANIFEST；missing 1=EV-H3-OVERNIGHT（8 小时过夜）；**tree_equiv 6**（conformance/realbench×2/elf/counts/manifest；crates/Cargo/Cargo.lock/targets 对 C 零差异 → 数值适用 C 树；commit 字段仍旧）；drift 5 全为上述 tree-equiv commit 绑定（+manifest.commit=34ce4f98）；**H2-NIGHTLY** 需新批（旧批 12-20）；**H3-OVERNIGHT** 需 8h 夜间窗口；→ 主线 M-01 owner 在 C 重生成或 Lead/independent 接受树等价 attestation；本线只做 verify/fix 侧 C 证据（未改主线证据/manifest）。
- **F-04 clean Linux VM（云镜像已批准/下载）**：Ubuntu 24.04 **noble-server-cloudimg-amd64.img** 已下载到 `Man大文件\f04-cloud`（607,831,552B；sha256 `8b30889c…` = TUNA `SHA256SUMS` 行；qcow2 3.5GiB virtual/580MiB；证据 `verify-f04-cloud-image-2026-12-22.txt`）；下一步 QEMU/cloud-init clean VM（离线 `-nic none`；VM 标 VM；WSL 非 clean OS；真机/物理 ENV_BLOCKED）；Windows 交互 clean VM 留明早/用户 ISO。
- **F-02 余项（rpm 只读核对）**：C rpm 已下载（`e4415cf1…`）；无 rpm 工具本地；可尝试 WSL 安装 rpm 后 `rpm --root`/载荷只读核对（若能；否则写 blocked/留明早）；硬断电/磁盘不足/离线/clean VM 如实；不改 dist/夹具。
- **状态**：F-03 在 C 审计完成（本文件）；**F-01/F-03 保持 OPEN**；关闭建议：F-01 最小条件（许可/SBOM 统一 MITNC—Windows 侧；Linux tar/deb LICENSE MITNC、无 SBOM；C 一致集；strict 0；provenance）→ Lead/independent 决定是否接受 Linux 无 SBOM 为余项；F-03 关闭需 F-04 + independent/Lead + EV 对齐（主线项树等价/重生成）+ IR-22 接受；**不自行关闭/不写通过**。

## 8. 02:xx 更新：F-04 clean Linux VM（C 固定 b1d569b8；VM；离线 `-nic none`）与 F-02 rpm

- **云镜像**：Ubuntu 24.04.5 LTS `noble-server-cloudimg-amd64.img`（`Man大文件\f04-cloud`；607,831,552B；sha256 `8b30889c…` = TUNA SHA256SUMS；qcow2 3.5GiB/580MiB）；clean VM 用 fresh overlay（12G；growpart→11G）+ cloud-init；phase1 在线仅注入脚本/取 C 资产/apt 装 rpm+cpio；**phase2 `-nic none` 离线**（`NET ifaces: lo`）；root 串口触发；**无管理员/UAC/提权**；`docs/l9.5/verify-f04-clean-vm-2026-12-22.{md,json}` + TCG 串口原始输出 `verify-f04-clean-vm-tcg-offline-serial-2026-12-22.txt`。
- **结果（TCG `-cpu max`）**：**41 PASS / 12 FAIL**；通过：C tar 安装 + `--version` commit C/LLVM 23.1.7 + doctor 0/0 + `new hello`；A→B(0.1.1 fixture) 升级、B→A 回滚、B-broken 失败自动回滚、卸载零残留/幂等；C deb 安装/doctor/卸载/用户文件保留；C **rpm `--root` initdb/安装/查询/payload 存在/卸载**。失败：`lanc run hello`（TCG 下 bundled **ld.lld segfault rc=139**；WHPX 下 bundled llvm-as SIGILL——guest 缺 AVX/FMA）；rpm 载荷抽取 11 项（Ubuntu `rpm2cpio` 报 "files over 4GB not supported by cpio, use rpm2archive instead"；`rpm --root` 正常）。**均为 hypervisor/工具链限制，非 C 资产缺陷**（C 的 GHA runner run 51068716346 linux-full 包内 doctor 0/0+hello、deb clean-env hello、rpm payload+--root 均通过；WSL 主机 CPU repair 475 hello 通过）。
- **F-04 状态**：clean VM 离线安装/升级/回滚/卸载/deb/rpm --root = 已验证（VM；虚拟）；**hello 构建/运行 = PARTIAL/环境阻塞**（QEMU CPU 仿真；非 C 缺陷）；Windows 交互/UAC/安装验收待 ISO（下载中）/明早（不申请提权）；持久 clean Windows VM、Fedora/RHEL、arm64、真机/物理仍 ENV_BLOCKED/未做；**F-04 保持 OPEN**；VM≠真机；不写通过。
- **F-02 rpm**：clean VM 本地验 `rpm --root` 安装/查询/卸载（gap 缩小）；payload 直接运行/doctor 未完成（rpm2cpio 工具限制/时间）→ 记本地 gap，CI step 12 间接；不自行关 F-02。
- **WSL rpm 载荷补测（F-02/F-01；非 clean OS）**：WSL Ubuntu 26.04.1 + rpm 6.0.1（Lead 授权）；C rpm（`e4415cf1…`）：`rpm -qpl` 28 路径（`/usr/lib/man-lang/{LICENSE,manifest.json,bin/lanc,lib/man/llvm/…}`；**无 sbom.spdx.json**）、`%{LICENSE}`=LicenseRef-MITNC-1.0、`rpm --root -i` rc=0 → payload `--version`=commit C+LLVM 23.1.7、`doctor` **0/0**、LICENSE MITNC、manifest commit=C/llvm 23.1.7/files=14/has_sbom=false、`--root -q/-e` rc=0 零残留 → **rpm 载荷直接运行/doctor/许可/manifest 已本地读**；C rpm **无 SBOM** 已本地确认（C 冻结限制；C+1 由 repair 481 补）；Inno 内部仍未读；详见 `verify-f02-rpm-payload-wsl-2026-12-22.{md,json}`；F-02 整体不自行关。
- **修复/C+1**：repair task-20（repair 481，post-C）Linux tar/deb/rpm 加 SBOM/LICENSE（`dist/linux/make-sbom.py`、`sbom-smoke.sh`、`audit-packages.py` 等）在 HEAD `fbc73002` 记录完成、待门后提交；**C+1 载体/范围待 Lead 明早决定**（纯 C+1 从 C 只加 Linux SBOM 修复，避免 B5 入 C+1）；C 固定 `b1d569b8`；C 的 Linux tar/deb 仍无 SBOM（冻结，不回填）；C+1 出后 verify 按 P5 §18 V-481-1/2/3 复审（tar/deb/rpm 内部 SBOM/LICENSE/manifest/sums + strict）；F-01/F-03/IR-22 保持 OPEN。

## 6. 边界

- 只读审计；未改 CI/核心/dist；未跑安装器/cargo/全量门；未下载 cloud image/Windows ISO；大文件在 `Man大文件`（不入库）；未重下资产（沿用 22:2x 下载的 C 9 项）；未替 independent/Lead 关闭 F-03/F-01/F-05/IR-21/IR-05/15；不写通过；VM≠真机；GHA runner≠持久 clean VM；WSL 非 clean OS；post-C 不混入 C；IR 结论归 independent/Lead。
- 关联：`verify-f03-candidate-c-full-audit-2026-12-22.json`、`verify-f05-devlatest-audit-b1d569b8-2026-12-22.{md,json}`、`verify-candidate-c-ev-alignment-2026-12-22.md`、`verify-f03-local-preaudit-contamination-2026-12-22.md`、`HANDOFF.md` §候选 C 冻结、`docs/l9.5/f05-release-hook-2026-12-22.md`、`docs/l7/acceptance-18.8.md`、`docs/l7/release-ci-hook-request-2026-12-22.md`、`docs/l9.5/independent-review-*`（task-19）。
