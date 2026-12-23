# 独立评审增量记录：F-04 clean Win11 发现 C/C+1 Windows full/Inno 缺 `uuid.lib`（IR-26 [P1]、IR-27 [P2]；2026-12-23 11:3x）

> 角色：独立评审 AI `independent-review`（L2 只读；不跑 cargo/check/QEMU/VM/构建/安装器；不改被审对象；只写 `docs/l9.5/independent-review-*`）。
> 性质：**P7/task-21 后的新增阻断记录**（非完整 P8 复评；P8 收口待修复/重测/C+2/审计后由 Lead 触发）。Lead 11:3x 告知 F-04 Windows clean VM 证据；本评审独立核对 Lead 证据/归档/脚本/SDK，不采信单方。
> 结论：**F-04 Windows 未通过；C+1（E=`6881e9a3`）Windows full/Inno 存在真实打包缺陷（缺 `uuid.lib` → clean Win11 `lanc build hello` 失败）；C+1 不能当 release-ready；F-03/F-04 保持 OPEN（IR-08 重开 OPEN）；F-01 元数据结论不受影响、保持 Lead 签核关闭（IR-07 CLOSED_BY_REVIEW）；修复→重打→clean Win11 复测→C+2（Lead 定）→审计/独立复评；不宣告 Gate-L/1.0/发布；P0 不 waiver；L2。**

---

## 1. 独立核对（本评审，只读）

| 项 | 结果 |
|---|---|
| Lead 证据/日志 | `docs/l9.5/f04-windows-clean-vm-lead-2026-12-23.md`；`Man大文件\f04-windows\f04-win-tests.log`（11:32:01–11:34:21；PS Direct；Hyper-V Gen1 `Man-F04-Win11-BIOS`；Windows 11 Enterprise LTSC Evaluation build 26100；Ethernet Disabled 离线） |
| 日志关键结果 | full：`--version`=commit `6881e9a3…`+LLVM 23.1.7（exit 0）、`doctor` 0/0（exit 0）、`new hello`/`--check` exit 0、**`build` FAIL exit 1：`lld-link: error: could not open 'uuid.lib': no such file or directory`**、`hello_exe_exists=false`；Inno：静默安装 exit 0、prefix/manifest 存在、`--version`/`doctor` 0/0、`new`/`--check` exit 0、**`build` FAIL exit 1（同 uuid.lib）**、卸载 exit 0/residue []/prefix 不存在；portable（slim）：`--version` commit E、`doctor` 3 errors（D4/D5/D6 无系统 LLVM，属 slim 预期限制，不作缺陷）；离线全程（Ethernet=Disabled，结束恢复 Up） |
| 归档 C+1 full zip（本评审独立读 `Man大文件\candidate-c1-6881e9a3`） | `man-lang-0.1.0-x86_64-pc-windows-msvc-full.zip`：449 entries；sha256 `cc9a3e62bbc35c2f…`（=归档/Lead）；**`uuid` 匹配条目 = 0**；`d.lib` 结尾条目 = 0；`lib/man/msvc/lib/x64/` 共 436 个 .lib（`um/` 426 + `ucrt/` 6 + 其他 4）；缺 `uuid.lib`/`dxguid.lib`/`dsound.lib`/`ADSIid.Lib`/`amstrmid.lib`/`dmprocessxmlfiltered.lib`/`fileextd.lib`；`ucrt.lib` 在 |
| C 归档 full zip（对照） | `candidate-C-b1d569b8`：449 entries；sha256 `71f1f384a3f57c84…`；**同样 `uuid`=0、`d.lib`=0**；436 .lib → **C 与 C+1 同样受影响**（C 为前一候选、已被 C+1 取代；两者 full/Inno 均不完整） |
| `dist/package.ps1` 过滤 | **`Get-ChildItem $src -File -Filter '*.lib' \| Where-Object { $_.Name -notmatch 'd\.lib$' }`**——C+1 E 树与当前工作树一致（尚未修）；PowerShell `-notmatch` 默认不区分大小写，`Uuid.Lib`（以及其它以 `d.lib` 结尾的 SDK release lib）被误排 |
| 本机 SDK（对照） | `C:\Program Files (x86)\Windows Kits\10\Lib\10.0.26100.0\um\x64\Uuid.Lib` **存在（8,969,608B）**；`um\x64` 中 `d.lib$` 结尾的 **release lib 共 28 个**（ADSIid.Lib/amstrmid.lib/d3dcsxd.lib/dmprocessxmlfiltered.lib/dsound.lib/dxguid.lib/fileextd.lib/FrameDyd.Lib/gpmuuid.lib/hid.lib/mbnapi_uuid.lib/mfuuid.lib/muiload.lib/PhotoAcquireUID.lib/Svcguid.Lib/t2embed.lib/taskschd.lib/TranscodeImageUID.lib/**Uuid.Lib**/vds_uuid.lib/vss_uuid.lib/wbemuuid.lib/wcmguid.lib/WiaGuid.Lib/winscard.lib/wmcodecdspuuid.lib/wsbapp_uuid.Lib/wuguid.lib）→ 该过滤不仅排 `uuid.lib`，还排了 27 个其它 SDK release lib（+预期排除的 debug `*d.lib`） |

**根因判定（本评审同意 Lead/verify 结论）**：`dist/package.ps1` 的 `-notmatch 'd\.lib$'` 误排 `Uuid.Lib`（及 27 个 SDK release lib）；C/C+1 的 Windows full/Inno 均**未捆绑 `uuid.lib`**；`lanc build hello` 的 `lld-link` 需要 `uuid.lib`（默认 CRT/库引入）→ clean Win11（无系统 SDK）链接失败；**真实打包/自包含缺陷（D53 self-contained 缺口）**，非环境问题（与 F-04 Linux QEMU CPU/rpm2cpio 环境失败不同）。

## 2. 新发现

| ID | 严重度 | 标题 | 说明/关闭条件 |
|---|---|---|---|
| **IR-26** | **P1** | **C/C+1 Windows full/Inno 打包缺陷：缺 `uuid.lib`（`package.ps1` 过滤 `-notmatch 'd\.lib$'` 误排 `Uuid.Lib` 等 28 个 SDK release lib）→ clean Win11 `lanc build hello` 链接失败；C+1 不可作 release-ready** | 影响：C+1 E=6881e9a3 full/Inno 在 clean Win11 上 `build` exit 1（`lld-link: could not open 'uuid.lib'`）；`doctor`/`--version`/`new`/`--check`/Inno 安装/卸载零残留通过；portable slim 无系统 LLVM 属预期。C 同受影响（历史候选）。F-04 Windows 未通过；F-03 候选集 Windows 功能不完整。**关闭条件**：修复 `dist/package.ps1`（复制全部 SDK release libs，或仅以显式 debug 清单排除；不得再用宽泛 `d\.lib$`）→ 重打 full/Inno → 新候选 **C+2**（Lead 定；C+2=C+1+package.ps1 修复，无 B5/crates/CI）→ 9 项一致集/Strict/audit/clean Win11 复测（full+Inno `lanc build hello` 通过、无 `uuid.lib` 缺失；`--version`=C+2/LLVM 23.1.7；doctor 0/0；Inno 安装/卸载零残留）→ verify/independent 复评；F-04 其余（升级/回滚/持久/Inno 内部/C+1 clean VM/Fedora/arm64/物理）。**不返工 C/C+1 归档**（保留为缺陷证据）；F-01 元数据关闭不受影响（IR-07 closed）。 |
| **IR-27** | **P2** | F-03/F-04 检测缺口：C+1 F-03 审计/CI "clean-PATH" 未检出缺失 SDK lib；GHA runner 系统 SDK 掩盖缺陷，需 clean-VM/clean-SDK link smoke | 观察：C+1 Strict/audit-packages 0（只验 hash/manifest/SBOM）；release windows-full step 10 "clean-PATH sanity（doctor 0/0 + bundled LLVM + commit + hello build/run）"与 CI 在 GHA Windows runner 上通过——runner 有系统 SDK/VS libs（`LIB`/SDK 路径），可能仍找到 `uuid.lib`，故未暴露；clean Win11（无 SDK）才暴露。**建议**：审计/CI 增补 **clean-SDK 链接 smoke**（清 `LIB`/`LIBPATH`/VS 环境后 `lanc build hello` 于仅捆绑库；或断言 full/Inno 内 SDK release import libs 齐全/`uuid.lib` 必在），或把 F-04 clean-VM build 作为 F-03/F-04 必要证据；关闭：CI/审计增强或 Lead/verify 书面接受 F-04 为唯一检出路径。 |

## 3. 对既有结论/状态的影响（供 P8 收口；本轮只记录，不完整复评）

- **F-04**：**未通过**（Windows clean VM `build` FAIL；Linux clean VM 41P/12F env/tool；Windows 升级/回滚/持久/Inno 内部、C+1 clean VM/Fedora/arm64/物理未做）；**IR-06 保持 OPEN**。
- **F-03**：**OPEN**（C+1 Windows full/Inno 在 clean Win11 不能 build hello；C+1 审计/9 项仍一致、Linux SBOM 已落位，但 Windows 功能缺陷 → 候选集不完整；待 C+2 修复重测 + F-04 + IR-22 限制 + F-02 + H3 + 签核）；**IR-08 由 `FIXED_AWAITING_REVIEW` → 重开 `OPEN`**。
- **IR-18/IR-19/IR-21/IR-22/IR-23**：C+1 **一致性/身份/冻结**（E=6881e9a3、9 项一致、F-05、D107、Linux SBOM、B5 排除）仍成立；但 **C+1 不是 release-ready**（IR-26）；C+1 保留为缺陷候选，**新候选 C+2 待 Lead 定**；IR-22 仍 `FIXED_AWAITING_REVIEW`（Linux SBOM 结论不受 Windows 打包缺陷影响）；IR-23 仍 `CLOSED_BY_REVIEW`（C+2 仍不得含 B5）。
- **IR-07/F-01**：**保持 Lead 签核关闭**（`CLOSED_BY_REVIEW`）；元数据/SBOM/许可结论独立于 Windows 构建库缺陷（Lead/本评审一致）；F-01 关闭限制仍入册（C 历史无 SBOM、Inno 内部未读、self-consistency）。
- **IR-04/IR-16/IR-24/IR-25/IR-10/11/12/09**：现状不变（EV p13、H3-overnight、verify md 笔误、IR-12 残余等）；**IR-26/IR-27 为新 OPEN**。
- **F-02**：Windows clean 安装/卸载已通过；升级/回滚/持久/Inno 内部仍待；F-02 余项保持 OPEN。**29/29 FI executed=0**；**P0 GAP-03/07/25 不 waiver**；**GAP-25 整体/GL-11 不关**；**Gate-L NOT PASSED/1.0 未完成/无发布**。
- **C+2 建议范围（Lead 定）**：C+1 E=`6881e9a3` + `dist/package.ps1` 修复（及必要测试/文档；**无 B5/crates/CI**）；重打 full/Inno（portable/sums/provenance 同步重算）→ 9 项一致集/release/Strict/audit（含 SDK lib 完整性/clean-SDK link smoke）→ clean Win11 复测 → verify/independent 复评（P8）。C/C+1 归档保留为证据；F-01 元数据结论沿用（若 C+2 改动仅 package.ps1/打包，SBOM/许可应保持；发布说明更新）。

## 4. 边界/在途

- 本评审只读：未改 `dist/package.ps1`/C/C+1/归档/CI/核心；未跑构建/安装器/VM；未重新打包/复测（待修复 AI/C+2）；F-04 Windows 结果为 Lead 实测日志+归档独立核对；未独立重跑 clean Win11（只读日志/zip/SDK/脚本核对）。
- 在途：修复 AI（用户已恢复）修 `package.ps1`；C+2（Lead 定）；F-04 Fedora/C+1 clean VM（verify，untracked WIP 未审）；F-04 Windows 升级/回滚/持久/Inno 内部；IR-25 文档（verify md 修改中，未审）；主线 B5-R23+（不入 C/C+1/C+2）。
- **结论**：**F-04 未通过；C+1 E 有 Windows 打包缺陷、不能当 release-ready；F-03/F-04/F-02/H3/29 FI/P0 保持 OPEN；F-01 保持关闭；修复→C+2→审计/独立复评（P8）后再出 F-03/F-04 关闭意见；不宣告 Gate-L/1.0/发布；P0 不 waiver；L2。**
