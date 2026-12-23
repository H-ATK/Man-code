# 修复 487（新窗口 485–524 / 项目 487）：C+3 第 10 资产 post-process 脚本 + 干跑（D114；2026-12-23）

> 修复 AI 新窗口（485–524）第 3 轮；项目 **487**；goal 轮次 2/40。
> 来源：**D114**（C+3 = C+2 E2 `be292d70` + repair-485 `28cecbb6`；`install.sh` 第 10 资产 9→10；repair 重打/资产/provenance/归档）；待修 `C+3 流程（D114）`。
> 范围：新增 `dist/c3_postprocess.ps1`（本地 post-process + 归档；不改 CI/workflow；不改 C/C+1/C+2）；干跑证据；**未触发 release/未上传**（修复侧无 gh/token）。

## 1. `dist/c3_postprocess.ps1`（新；本地、无网络；写仅限 `-ArtifactsDir`/`-ArchiveDir`/`%TEMP%\c3-postprocess-*`）

流程（输入：E3 release 产出的 9 资产下载目录 + 交付 `install.sh`）：

1. 校验 `install.sh` sha256 == `38645def…`（变则报错提示按 D114 重冻结+重跑 FI 19/19+clean VM）；复制入 artifacts 目录。
2. 重建 `SHA256SUMS` = 现有行 + `install.sh`（**6 行**：full/portable/Inno/deb/rpm/**install.sh**；排序；丢弃缺失文件的行）。
3. `scripts/install-verify-artifacts.ps1 -ArtifactsDir <dir> -ExpectCommit <E3> -Strict -Json <audit>`（**不改**该 verify 工具；`install.sh` 入 sums 后 audit findings=0）。
4. `dist/provenance.ps1 -ArtifactsDir <dir> -Commit <E3> -RunId <run> -Ref candidate-c3 -Workflow release -AuditJson <audit> -Out <dir>\release-provenance.json -Strict`（**无需改**：`install.sh` 自动入 assets → **assets=9**（8+install.sh；provenance 自身除外）；`sums_ok=true`；`unlisted_in_sums=[]`）。
5. 归档 `-ArchiveDir`：**10 项**（`install.sh`, full, portable, Inno, tar, deb, rpm, `SHA256SUMS`, `SHA256SUMS-linux`, `release-provenance.json`）+ `ARCHIVE-SHA256.json`（schema `man-candidate-c3-archive/v1`；files=10；commit/E3、base C+2、repair-485、install_sh_sha256、release_run）+ `ARCHIVE-README.md`（10 项清单、`install.sh` 第 10 项 sha、tar 不含 installer、获取/校验方式、状态不写通过）+ audit 附件（audit-step.log / provenance-step.log / install-verify-artifacts.json）。
6. 打印 token 持有者的 GitHub 侧命令（`gh release upload dev-latest install.sh SHA256SUMS release-provenance.json --clobber`；随后下载 10 项复核）。
- 说明：步骤日志/审计 JSON 写在 **`%TEMP%\c3-postprocess-<E3>`（artifacts 目录之外）**，避免被当成资产（初版放 artifacts 目录内会导致 provenance 把日志算作资产/读取占用冲突——已修）。
- 脚本为 ASCII（PS5.1 安全）；archive README 英文（如需中文归档说明可另写；`ARCHIVE-SHA256.json` 机器可读）。

## 2. 干跑（**机制验证，非候选**；C+2 8 资产 + 交付 install.sh；`docs/l6/repair-487-c3-postprocess-dryrun-2026-12-23.json`）

命令：`dist\c3_postprocess.ps1 -ArtifactsDir C:\tmp\c3sim2 -InstallSh dist\linux\install.sh -Commit be292d70… -RunId 51250121568 -ArchiveDir C:\tmp\c3sim-archive`（sim 用 C+2 资产/commit 以验证串联；**非 C+3**）。

- `install.sh sha256 matches expected (38645def84d7..., 33373 bytes)` ✓
- `SHA256SUMS rows (6)`：install.sh `38645def…` + deb `a1bf8ec8…` + rpm `d57859f5…` + full `2bf9c95a…` + portable `a40e4a18…` + Inno `faef1cec…`（= C+2 archive 值）✓
- `install-verify-artifacts -Strict -ExpectCommit be292d70`: **exit 0**（findings=0）✓
- `provenance`: **assets=9**（install.sh + 8 资产）、`sums_ok=true`、`unlisted=0`、`commit=be292d70`、`run=51250121568`、audit findings=0 ✓
- 归档：**10 项** + `ARCHIVE-SHA256.json`（files=10、install_sh=`38645def…`、run=51250121568）+ `ARCHIVE-README.md` + audit 附件 ✓ → **`C+3 POST-PROCESS PASS`（exit 0）**
- 结论：**D114 第 10 资产工具链已就绪**（现有 audit/provenance 无需改动；install.sh 入 `SHA256SUMS` 即可）；verify 的 `verify-c3-10th-asset-tool-dryrun-2026-12-23.json`（OK）与本干跑一致。

## 3. E3 / release 状态与阻塞（如实）

- **E3 已备**：`origin/candidate-c3` = **`f989ef49`**（`C+3 证据 E3——base E2 be292d70 + repair-485 28cecbb6；10 项（9+install.sh）`；前驱 `3258dd67` C+3 源）；diff vs E2 仅 repair-485 delta + C+3 证据/docs（无 crates/CI/B5）。
- **未触发 release**：D114 走 `workflow_dispatch` on `candidate-c3`（E3）得 9 资产；**修复侧无 `gh` CLI / 无 `GH_TOKEN`** → 不能触发，也不能 `gh release upload` 第 10 项。
- **`main` 上 run 541（head `28cecbb6`, event=push）不是 C+3**：它是 main 推送触发（含 B5-R24/D112-113 文档等；非 E3、非 10 项集）；不要把它当 C+3 归档。C+3 以 E3 release + post-process 归档 `candidate-c3-f989ef49` 为准。
- **需要**：Lead/用户带 token ① `workflow_dispatch` on `candidate-c3`（E3）→ 等 9 资产上传 dev-latest；② 运行 `dist/c3_postprocess.ps1` 前先下载 9 资产（或由 repair 在拿到下载目录后执行 post-process；上传仍需 token）；③ 上传 install.sh/SHA256SUMS/release-provenance.json 到 dev-latest；④ 下载 10 项 → audit/provenance/归档 → verify clean VM（**C+3 tar + 交付 install.sh**；FI 19/19 主链 + C+3 fresh/升级/回滚/卸载/零残留）→ independent P11 → Lead 冻结。
- 若 release 路径持续阻塞：按 D114 可退“本地重打+归档”，但须**显式声明**给 P11（不静默替换）；修复侧需 Lead 明确后再执行（本地重打需 E3 构建环境/身份，且不能冒充 GHA run）。

## 4. 边界 / 待修

- 干跑用 C+2 资产（sim）；**不是 C+3 构建/候选**；C/C+1/C+2 归档未动；C+2 仍缺陷候选/不可 release-ready；C+3 未构建/未冻结/未发布；**Gate-L 未过、无发布、1.0 未完成**。
- 待修 `C+3 流程（D114）`：追加本干跑与 token 阻塞；FI-FIND-01/02 仍待 C+3+P11；F-03/F-02/IR-29/临时目录/§18.8 不动。
- 下一步（修复侧）：token 就绪后执行 post-process+归档；或按 Lead 指示本地重打；其余等待 verify/independent/Lead。
