# 待修专项第 476 轮（修复 AI 新窗口 463–502 第 14 轮）：F-05/F-03 CI 挂接请求（portable + 审计 + provenance）+ 机制仿真 + 临时目录复扫（2026-12-22）

> 修复 AI 新窗口（463–502）第 14 轮；项目 **476**；goal 轮次头 15/40。
> 来源：待修 **F-05 余项 / F-03 余项（D107）**：`release.yml` 挂接 portable + `release-provenance.json` 重发一致集；HANDOFF 20:2x：**F-05/候选 C 当前最高优先；owner=主线（release.yml）+ Lead 评审；时点=B4-R7/下一次 release run**；修复 AI **不改 workflow**。
> 范围：新增请求文档 `docs/l7/release-ci-hook-request-2026-12-22.md`（可粘贴 YAML 步骤 + 验收清单）、机制仿真（非候选）、临时目录复扫；**未改 `.github/workflows/**`**；不碰核心/主线 WIP。

## 1. CI 挂接请求（F-05/F-03；交主线/Lead）

- **缺口**：`release.yml` `windows-full` 只构建/上传 full+Inno；**portable 不构建/上传** → dev-latest portable 仍旧 12-12（`baee3aba…`）；无 provenance；`SHA256SUMS` 重建会把上一轮 provenance 误纳入（需排除）。
- **请求内容**（`docs/l7/release-ci-hook-request-2026-12-22.md`；3 处、可直接粘贴）：
  1. 在「Build + package Windows full」后插入：**portable**（`dist/package.ps1 -SkipBuild -Commit $env:GITHUB_SHA`，非 -Full，复用刚构建的 release lanc）+ **重新 stage full**（`-Full -SkipBuild -KeepStage -LlvmBin $env:LLVM_BIN -OutDir dist/out -Commit $env:GITHUB_SHA`，供 Inno 使用）。
  2. 上传步骤：`$paths` 加 portable；`$map` 加 portable digest；dev-latest 汇总排除 `SHA256SUMS|linux|release-provenance`。
  3. 新增一步（SHA256SUMS 上传之后）：`gh release download dev-latest` 到临时目录 → 删除旧 `release-provenance.json` → `scripts/install-verify-artifacts.ps1 -ArtifactsDir <dir> -ExpectCommit $env:GITHUB_SHA -Strict -Json <audit>` → `dist/provenance.ps1 -ArtifactsDir <dir> -Commit $env:GITHUB_SHA -RunId $env:GITHUB_RUN_ID -Ref $env:GITHUB_REF_NAME -Workflow $env:GITHUB_WORKFLOW -AuditJson <audit> -Out <prov> -Strict` → `gh release upload dev-latest <prov> --clobber`。
- **验收清单**（文档 §3）：run head=C（C > `a7ae78bf` 且含 `f32dc2ca`）→ dev-latest 9 项资产（full/portable 新/Inno/tar/deb/rpm/SHA256SUMS 含 portable 新行/ SHA256SUMS-linux / provenance）→ 重新下载 Strict findings=0 → provenance commit=C/run id/sums_ok/audit findings=0/`is_signed=false`/`is_release=false` → portable zip manifest commit=C、LICENSE MITNC、SBOM LicenseRef-MITNC-1.0 → F-03/F-05/F-01 复评（候选 C 冻结后；若仅预审仍标 pre-audit）。
- **归属/边界**：修复 AI 只提请求+生成器/审计脚本+仿真；**未改 workflow**；portable 为 slim（与既有语义一致）；无签名（D48）；provenance 不进 SHA256SUMS（自引用）。

## 2. 机制仿真（本机；**仅验证脚本串联，不是候选/预审**）

- 构造 `C:\tmp\ci-sim`：本机 `0c7224aa` Windows 3 资产（full/portable/Inno，硬链接自 `dist/out`）+ Lead 下载的 run-503（`8a7c77e5`）Linux 3 资产（tar/deb/rpm）+ 按 CI 约定重算 `SHA256SUMS`（full/portable/Inno/deb/rpm）与 `SHA256SUMS-linux`（rpm/tar/deb）。**故意混合两个 commit**（只测串联）。
- `install-verify-artifacts.ps1 -ArtifactsDir <sim> -ExpectCommit 0c7224aa -Strict` → **exit 0、findings=[]、sums_ok=true、unlisted_local=[]**。
- `dist/provenance.ps1 -ArtifactsDir <sim> -Commit 0c7224aa… -RunId 51032470153 -Ref main -Workflow release -AuditJson <audit> -Out <prov> -Strict` → **exit 0**；`assets=8`、`sums_ok=true`、`unlisted_in_sums=[]`、`audit.findings=0`、`ci.run_id=51032470153`、`ci.run_url=https://github.com/H-ATK/Man-code/actions/runs/51032470153`、`is_release=false`、`is_signed=false`。
- **如实局限**：审计对 zip 校验 `manifest.commit`，对 Linux 资产只校验 sums/魔数（不解包 manifest）→ **不能靠审计证明 Linux 与 Windows 同 commit**；同 commit 由 CI 同一 run（GITHUB_SHA + `needs: linux-full`）与 Linux job 内断言保证；可选后续增强 audit 解 tar/deb/rpm manifest（F-06 增强）。故仿真只证明**脚本串联可用**，不证明候选。

## 3. 临时目录复扫（第 2 轮卫生；>30min 门残留目录）

- `scripts/temp-hygiene.ps1 -MinAgeHours 0.5 -DirsOnly -Force -Json docs/l6/repair-476-temp-hygiene-2026-12-22.json`：scanned=69985、matched=81、targets=**14**、DELETED=**14**（0.5MB，如 `lanc-tests`/`lanc-25916`/`lanc-13624`/`lanc-boot`/`lanc-atomics` 等 19:46–20:02 门残留）→ 余 67 项（57 目录 + 10 文件；当日/在跑门产生，保留）。
- 说明：`-MinAgeHours 0.5` 仅用于已结束门（≤30min 的当前门目录保留）；测试固定名目录跑测后仍残留（脚本可重复，待办余项保持：跑测后重跑）。

## 4. rpm 本地核验（本轮未做，如实）

- WSL：无 `rpm/rpmbuild/rpm2cpio/cpio`、`sudo` 需密码（不能 `apt install rpm`）、`python3` 无 `pip`（不能装 `rpmfile`）→ 本轮**未做 rpm 载荷本地解包/运行**；不采用 sudo/提权。
- 现有证据：CI run 503 `linux-full` job 对 rpm 有 `rpm2cpio|cpio` 解包 + `rpm --root` 安装/查询/卸载 + `--version`/doctor/hello 断言（CI 结果）；本地已验 tar（473/474）与 deb（475，同 tar/同树 payload）→ rpm 本地装/升/回滚仍 **ENV_BLOCKED**，保持余项。

## 5. 验证汇总 / 边界

- 本轮：CI 请求文档与机制仿真通过（above）；临时复扫 14 项；未改产品代码；`dist/out`/`dist/stage` 未动（stage 448/0 保持）。
- 边界：CI 请求未应用（owner 主线/Lead）；候选 C 未冻结；dev-latest 仍非一致集（portable 旧/provenance 缺）；rpm 本地未验；硬断电/磁盘不足/离线/clean VM/arm64 未做；**Gate-L 未过、无发布、1.0 未完成**。

## 6. 待修清单同步

- **F-05 余项**：+ CI 挂接请求文档与机制仿真（476）；**owner=主线（release.yml）+ Lead**；剩：应用并重发一致集（portable+provenance）。
- **F-03 余项**：+ F-05 请求已交（476）；剩：C 冻结（> `a7ae78bf` 含 `f32dc2ca`）+ 一致重发 + 新 C 全量 pre-audit/候选审计 + F-04。
- **临时目录卫生（余项）**：+476 复扫（>30min 门残留 14 项/0.5MB；余 67 项为当日）；脚本可重复。
- F-02 余项/F-04/§18.8/DAP 长期不动。

## 7. 主线 / 锁 / 清理

- 主线 B4-R7 完成（Linux full 转 blocking；第 2 绿 `f32dc2ca`；观察期退出核对中——以 HANDOFF 为准）；本轮无门/锁冲突；提交按 owner 校验取/放；未触碰主线/并行 WIP；`C:\tmp\ci-sim*`、日志、`repair-476-temp-hygiene-*.json` 外的临时已清。

## 8. Inno 夹具污染 `dist/out` 事故与恢复（同轮收尾，如实）

- **事故**：`inno-upgrade-smoke.ps1` 旧版（475 改 TEMP 布局之前）把夹具安装器编译到真实 `dist/out`（`OutputDir=..\out`）→ 20:17–20:22 的运行把真实 `ManLang-Setup-0.1.0-x64.exe`（85.56MB/`788f5538…`）覆盖为 2.01MB 夹具，并留下 `ManLang-Setup-0.1.1-x64.exe` 夹具；`SHA256SUMS` 仍旧 → **本地 pre-audit 失效**（Lead/verify 20:36 发现并记 `88c78972`/HANDOFF；F-01 保持）。
- **恢复**：删 0.1.1 夹具；从已恢复 full stage（448/0，`0c7224aa`）重跑 ISCC（122s）→ Inno **85.56MB、sha256 `788f55381eedf986…`（与事故前一致，确定性）**；full `c0c73c49…`/portable `a377b477…` 未变；重算 `SHA256SUMS`；`-ArtifactsDir dist\out -ExpectCommit 0c7224aa -Strict` → **exit 0、findings=[]**（`docs/l6/repair-476-f03-candidate-audit-restored-2026-12-22.json`）；provenance 重生成（`docs/l6/repair-476-f03-candidate-provenance-restored-2026-12-22.json`；assets=4、sums_ok、audit findings=0）。
- **守卫**：`inno-upgrade-smoke.ps1` TEMP 布局（475）+ 新增「真实 `dist\out` Inno 运行前后 hash 不变」断言（本轮实测 unchanged；smoke ALL PASS）；`install-upgrade-smoke.ps1` 用 `%TEMP%`；真实构建脚本（`inno-smoke.ps1`/`package.ps1`）按设计写 `dist/out`，非夹具。
- **状态**：本地 pre-audit 恢复；候选仍须 D107 一致 CI/dev-latest 集；F-01 保持待 verify 复审。另：`docs/l7/release-candidate-assets-2026-12-22.md` 加 §6；`docs/l6/repair-475-*.md` 加补记。
