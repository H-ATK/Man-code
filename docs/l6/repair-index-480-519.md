# 修复 AI 新窗口（480–519）逐轮证据索引

> 用户 2026-12-22 22:05：清除后台准备好的带发送目标 → 重开 40 轮；无待修即停。
> 新窗口 40 轮 = 项目 480–519（goal 轮次 1/40 起；新 goal `goal-abc2e9f2-956b-49e7-bf07-ca12c8953254`）。
> 每轮证据 `docs/l6/repair-<项目>-*.md`（+ JSON）；验收同步 `docs/l7/acceptance-18.8.md` §0.4；待修同步 `规划清单/Man语言-待修清单.md`。
> 口径：**Gate-L 未过、无发布、1.0 未完成**；候选 C 冻结/复评属 verify/independent/Lead。

| 项目 | 证据 | 摘要 |
|---|---|---|
| 480 | [`repair-480-f05-consistent-set-verification-2026-12-22.md`](repair-480-f05-consistent-set-verification-2026-12-22.md) | **F-05 修复侧关闭 + F-03 一致集复核**：主线 `a2443e97` 接入 portable+审计+provenance（采纳 476 请求）；run 51068716346@`b1d569b8` 成功；dev-latest 9 资产一致（full `71f1f384`/portable 新 `cb3280e8`/Inno `94a8c480`/tar `802addbf`/deb `9eeb81ae`/rpm `e4415cf1`/sums `15f87f0d`/sums-linux `15cb9514`/provenance `3ed9c0e0`）；provenance commit/run/sums_ok/audit findings=0/is_signed=false/is_release=false；portable 包 Strict findings=[]、LICENSE MITNC、SBOM SPDX、slim；lanc commit `b1d569b8`+LLVM 23.1.7、doctor 0/0、hello build+run 0；祖先含 `f32dc2ca`/`a7ae78bf`；F-05 删、F-03 更新为 owner/verify 待办；大件未本机重下（三方 digest 一致+CI Strict）；F-04/离线/CSV/arm64 未做 |
| 481 | [`repair-481-linux-sbom-2026-12-22.md`](repair-481-linux-sbom-2026-12-22.md) | **Linux tar/deb/rpm 补 SBOM/许可一致性（task-20；post-C；C+1 候选修复；C=`b1d569b8` 不动）**：C 的 Linux tar/deb 有 LICENSE（MITNC）但无 SBOM（IR-22/F-03/F-01）；新增 `dist/linux/{package_meta,make-sbom,audit-packages}.py`；`package-full.sh` 生成 sbom+回填 manifest；`make-deb.py`/`make-rpm.py` fail-closed 校验 + `/usr/lib/man-lang` 与 `/usr/share/man-lang` 双落点 + 构建后读回/`rpm -qpl`+`%{LICENSE}` 自检；格式与 Windows `sbom.ps1` 逐字段一致（`LicenseRef-MITNC-1.0`/host/commit/llvm/files=manifest−sbom/DESCRIBES+CONTAINS）；install smoke 夹具（LICENSE MITNC + 真实 SBOM 形状）ALL PASS（37/14/50）；TEMP WSL 验证：新 tar/deb 审计 0 findings、旧 builder 6 findings、旧 C 归档检出 sbom 缺失、篡改/缺 sbom/旧 MIT 均拒绝；未写 `dist/out`/`dist/stage`、未动 C/归档/B5/CI/release.yml；C+1 载体/分支待 Lead 明早定；F-01/F-03/IR-22 保持 OPEN；不宣告 C+1/发布/1.0 |
| 482 | [`repair-482-f04-uuid-lib-packaging-fix-2026-12-23.md`](repair-482-f04-uuid-lib-packaging-fix-2026-12-23.md) | **F-04/F-03/F-02：Windows 打包缺陷 `uuid.lib` 修复（IR-26/IR-27）**：`package.ps1` 过滤 `d\.lib$` 误排 28 个 release lib；修：显式 debug 清单（ucrtd/libucrtd）+ um 全量 454 + full 必需库守卫；新增 `clean-sdk-link-smoke.ps1`（F2P：旧 C+1 full FAIL 14/`could not open uuid.lib`；修复 full+Inno ALL PASS 54）；重建（lanc=E；full `c4582a3d` 153,576,935B / Inno `727173d5` 91,177,324B；stage 477/um 454/uuid 1；audit findings=[]；`dist/out`/C/C+1 归档未动；`Man大文件\f04-fix-482`）；剩：C+2（Lead）、clean Win11 复测（Lead/verify）、independent P8/verify、升级/回滚/持久 clean Win/Inno 内部 |
| 483 | [`repair-483-f04-28-release-libs-2026-12-23.md`](repair-483-f04-28-release-libs-2026-12-23.md) | **F-04：28 release libs 逐项复核（Lead 交接要求）**：旧 C+1 full um=426/0-of-28；修复 full um=454/**28/28**；修复 Inno 安装树 um=454/**28/28**+Uuid.Lib、安装/卸载 exit0；`clean-sdk-link-smoke.ps1` 加 `-RequireAll28`（修复 ALL PASS/旧 FAIL 15）；JSON `repair-483-f04-28-release-libs`；界限：post-C+1 构建非候选、clean Win11 复测待 Lead/verify、C+2 由 Lead 定 |
| 484 | [`repair-484-c2-applicability-handoff-2026-12-23.md`](repair-484-c2-applicability-handoff-2026-12-23.md) | **C+2 适用性 + 交接停止**：E 树（6881e9a3）+ `f56194ea` 两代码文件 clean apply（2 files +237/−1，无冲突）；verify fix482 inventory **PASS**；根因/建议一致；修复侧可做已尽（剩 Lead C+2、clean Win11 复测、verify/independent P8、环境余项）→ 按用户指示停止并清空后续轮次；无代码改动 |



