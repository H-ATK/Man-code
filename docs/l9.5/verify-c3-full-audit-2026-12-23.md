# 候选 C+3 / E4（`9b504a93`）全 10 项交付审计（verify-release；2026-12-23 19:2x–19:4x；**本地重打 D116，非 GHA**）

> 角色：并行 AI-2 `verify-release`（task-14）。依据 **D114/D115/D116/D117**；**C+3 候选/release head = E4 `9b504a935b7b12dfb8260fbba82ce7a59e1523e8d29595639352f2fa1a4263c2`**；**E3 `f989ef49` 作废**；**E4 CI `51314533415` = success**（`candidate-c3-e4-gate-2026-12-23.*`）。
> 交付载体：**`Man大文件\candidate-c3-9b504a93`**（repair-491；**本地重打**：6 包 + `install.sh` 第 10 项 + sums + local-build provenance + 证据；**未上传 dev-latest、无 GHA run**）。**C+2 保留缺陷候选**；C/C+1/C+2 归档未动；**B5 不入**；不写 29/29、F-04 全过、C+2/C+3 release-ready、发布；P0 不 waiver；L2。
> 证据：本文件 + `verify-c3-10-consistency-2026-12-23.json` + `verify-c3-strict-2026-12-23.json` + `verify-c3-audit-packages-2026-12-23.json` + `verify-c3-rpm-wsl-raw-2026-12-23.txt` + `verify-c3-clean-sdk-inventory-2026-12-23.json` + `verify-c3-clean-sdk-runhello-2026-12-23.json` + clean VM `verify-c3-clean-vm-2026-12-23.*`（另见）+ `candidate-c3-e4-gate-2026-12-23.*`。

## 1. 交付面（10 项 = 9 资产 + release-provenance.json；`SHA256SUMS` 6 行 / `SHA256SUMS-linux` 4 行；tar 不含 installer）

| 项 | bytes | sha256（短） | 备注 |
|---|---|---|---|
| `man-lang-0.1.0-linux-x86_64-full.tar.gz` | 174,092,736 | `dc6e629c6a46` | manifest.commit=**E4**；llvm 23.1.7；15 files；**install.sh 不在 tar** |
| `man-lang_0.1.0_amd64.deb` | 172,912,320 | `5ee3366af206` | manifest.commit=E4（audit-packages OK） |
| `man-lang-0.1.0-1.x86_64.rpm` | 129,349,747 | `d51b8ea7e39b` | manifest.commit=E4；WSL rpm 23 PASS |
| `man-lang-0.1.0-x86_64-pc-windows-msvc-full.zip` | 153,577,381 | `5ef6190c6aa0` | 477 entries；manifest.commit=E4；llvm 23.1.7；crt bundled；libs 464/um 454/uuid 9；clean-SDK PASS |
| `man-lang-0.1.0-x86_64-pc-windows-msvc-portable.zip` | 1,772,127 | `7b9c00599033` | 7 entries；commit=E4 |
| `ManLang-Setup-0.1.0-x64.exe` | 91,195,647 | `fb79f43c41d2` | full Inno（E4 full stage）；repair `inno-smoke -Full` ALL PASS（141s） |
| `install.sh`（第 10 项） | 33,373 | **`38645def84d7…`** | = E4 = `28cecbb6` = verify 19/19 复测快照；**tar 不含**；sums 6/4 行均含 |
| `SHA256SUMS` | 592 | `98d3fd81fcff` | **6 行**（full/portable/Inno/deb/rpm/install.sh） |
| `SHA256SUMS-linux` | 372 | `993b933a9aaa` | **4 行**（tar/deb/rpm/install.sh） |
| `release-provenance.json` | 12,319 | `7189d5026fc5` | **local-build**：commit=E4；`local_build=true`；`ci.run_id=local`；`run_url=""`；`kind=local-rebuild-candidate`；assets=9；items_total=10；sums_ok=true；unlisted=[]；is_signed=false；is_release=false；installer=`38645def…` |
| 证据（非 10 项） | — | — | `ARCHIVE-SHA256.json`（files=10；E4/install_sh/repair_485/base/c2/e4_ci_run 字段）、`ARCHIVE-README.md`、`LOCAL-BUILD.md`、构建/smoke 日志、审计日志 |

## 2. 审计结果（verify 独立；只读）

- **10 项一致集**（`scripts/verify-c3-10-consistency.py --dir <archive> --expect-commit 9b504a93 --expect-install-sha 38645def… --items 10`）：**PASS 14/0**——10 项齐备；`SHA256SUMS`/`SHA256SUMS-linux` 逐行匹配、并集=6 二进制+install.sh；install.sh 在 6/4 行均 hash=`38645def…`；provenance commit=E4、assets=9（6 二进制+install.sh+sums2）、sums_ok=true、unlisted=[]、is_signed/is_release=false、逐资产 hash 匹配；ARCHIVE-SHA256 files=10 且 hash 匹配。
- **Strict**（`install-verify-artifacts.ps1 -Strict -AuditLinuxInternals -ExpectCommit 9b504a93`，干净 10 项目录）：**exit 0 / verdict OK / findings 0**；unlisted 仅 `release-provenance.json`；`linux_internals` 通过（rpm 宿主限制 note：本机无 rpm2cpio/cpio，rpm payload 由 WSL rpm 单独审）。
- **audit-packages.py**（tar/deb/rpm + `SHA256SUMS-linux`；expect=E4）：**exit 0 / verdict OK / findings 0**；三包 manifest.commit=**E4**；sums=4 entries（含 install.sh `38645def…`，match=true；`install.sh` 标 audited=false 非包内部件）；tar：kind=portable-tar-full、15 files、llvm 23.1.7、SBOM 14 files/SPDX-2.3/MITNC。
- **WSL rpm 6.0.1**（非 clean OS；`scripts/verify-linux-rpm-wsl.sh`）：**23 PASS / 0 FAIL / 0 SKIP**（`rpm -qpl` 30 路径、LICENSE=MITNC-1.0、payload lanc=E4+LLVM 23.1.7、SBOM、`rpm --root` install/erase、零残留）。
- **clean-SDK inventory**（full zip；`scripts/verify-clean-sdk-link-smoke.ps1 -InventoryOnly -RequireAll28`）：**PASS**——entries **477**、libs **464**、um **454**、ucrt 6/msvc 3/clang 1、uuid **9**、28/28、required 0 missing；manifest commit=E4、llvm 23.1.7、crt bundled。**注意**：脚本 `-ExpectCommit` 需**完整** 40 位 hash（首次传短 hash 报 `manifest.commit=9b504a93… != ExpectCommit 9b504a93`；改完整 hash 后 PASS；非资产问题，已记录）。
- **clean-SDK RunHello（宿主 env 代理；非 clean VM）**：**PASS**——清空/置 `C:\__no_sdk__`：LIB/INCLUDE/LIBPATH/VCINSTALLDIR/VCToolsInstallDir/WindowsSdkDir/WindowsSdkVerBinPath/UniversalCRTSdkDir/MAN_LLVM/MAN_HOME；PATH=`C:\Windows\System32;C:\Windows`；`lanc new/--check/build/run` hello → `hello.exe` 构建并运行；version=`9b504a93…`+LLVM 23.1.7；doctor 0/0（`verify-c3-clean-sdk-runhello-2026-12-23.json`）。
- **repair 侧本地构建/冒烟**（`repair-491`；非 verify 独立）：Windows `package.ps1 -Full`（static CRT、MAN_COMMIT=E4）、portable、Inno；`inno-smoke.ps1 -Full` **ALL PASS**（141s）；WSL 归档 tar+交付 install.sh 安装 smoke（payload validation 15 files、E4、doctor 0/0）；Linux musl lanc 交叉构建 + tar/deb/rpm。细节见归档 `LOCAL-BUILD.md` 与日志。
- **clean VM（E4 tar + 交付 install.sh；离线；19 项）**：**19/19 PASS**（`verify-c3-clean-vm-2026-12-23.{md,json,raw,run.sh}`）——E4 tar sha256 `dc6e629c…`、交付 install.sh `38645def…`、tar manifest.commit=E4、tar 内 installer=0；A fresh E4；FI-FIND-01 损坏拒绝/旧安装完整/有效 C+2↔C+3 升级回滚；FI-FIND-02 真 220MB ENOSPC 无半装/旧半装基线/plain 拒绝/force/clean-partial 清理；**D4 用户文件保留已闭环（`keep-me`）**；corrupt manifest/非 root 拒绝；`--modify-path` 成对；零残留。

## 3. 判定（C+3 交付面；不写 release-ready）

- **C+3/E4 10 项交付面自洽 + 审计通过 + clean VM 19/19 PASS**：10 项一致集 PASS；Strict 0 findings；audit-packages 0 findings；WSL rpm 23/0/0；clean-SDK inventory/RunHello PASS；clean VM 19/19（E4 tar+交付 install.sh；D4 闭环）；install.sh=`38645def…` 与 E4/交付/复测一致；tar commit=E4；tar 不含 installer；local-build provenance 明确（`run_id=local`、无 GHA run/URL、未上传 dev-latest；E4 CI 另证）。
- **E4 身份/计数口径（D117/IR-34）**：分支 manifest/gate 仍 E3 期；以 E4 CI `51314533415` success + 归档 README/logs/ARCHIVE-SHA256 + local provenance + main D115–D117 + `candidate-c3-e4-gate`/readiness + independent P11 IR-34 覆盖；**不新增 E5**；**不冒充 GHA**；计数 E4 实测（本地 checks 385/1；workspace 1753/6/1747/1749 延续 E2、不写 1771）。
- **未做/待**：**independent P11**（10 项/local-build 声明/E4 范围/clean VM 两 hash/IR-31/32 闭合意见/IR-34/C+2 保留/残余限制）；Windows clean VM FI 批次（Lead/用户）；F-02 余项/F-03 关闭；H3 22:00；E01/E02（H3）；**C+3 冻结/发布由 Lead/用户定**；**不写 release-ready/已发布**；P0 不 waiver；L2。

## 4. 限制（如实；P11 必列）

- **本地重打（D116）**：非 GHA 构建、无 GHA run id/run_url；未上传 dev-latest；构建宿主为同一机器（Windows 10 + WSL2 Ubuntu 24.04）；Windows Inno build/`inno-smoke` 与 Linux musl/tar/deb/rpm 由 repair 本地完成；**clean Win11 正式复测由 Lead/用户**；本机 clean-SDK RunHello 为 **env 代理**（非 clean VM）。
- **VM/QEMU TCG** 非物理；clean VM 用 E4 tar + 交付 install.sh；C+2 tar 仅作回滚/损坏基线；旧 installer `bd6cdfae…`（C+2 E2）。
- **安装器与 tar 分离**：用户须同时取得 10 项（或 tar+install.sh）；漏取 installer 风险为交付面/文档验收项（D114）。
- **IR-28 flake**：本地 checks run1 383/1（`no_alloc_rejects_indirect_calls`）→ run2 384/0/1；非 E4 引入；E4 CI 绿（run 51314533415）；CI/门观察继续。
- **回滚恢复树损坏负例**仅 repair fixtures；**D4 用户文件保留**在 clean VM 用“loop 写满前先放 user-keep”（C+2 复测时该点未验；E4 clean VM 见 `verify-c3-clean-vm`）；未覆盖真断电/物理/Windows 注入。
- 不写 29/29、F-04 全过、F-03 关闭、C+2/C+3 release-ready、发布；P0 不 waiver；L2。
