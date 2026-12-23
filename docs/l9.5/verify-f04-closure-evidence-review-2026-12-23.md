# F-04 带限制关闭证据复核（verify-release；对照 `f04-closure-with-limitations-2026-12-23.md`；**不代签/不写全过/待 independent 最终复核**）

> 角色：并行 AI-2 `verify-release`（task-14）。Lead 16:1x 恢复指示：F-04 关闭证据=`docs/l9.5/f04-closure-with-limitations-2026-12-23.md`（用户签核；限物理/arm64/Inno 内部/硬断电/同 VM 无快照/RHEL 9 不支持；不写全过）；independent 正在做最终 F-04/F-03 复核。本文件只做**证据存在性/一致性/口径复核**（verify 不代签；不改 Lead 记录；不写 F-04 全过/关闭决定；F-03 保持 OPEN）。证据：本文件 + `f04-closure-with-limitations-2026-12-23.md`（Lead，用户签核）+ 下列各证据；FI 结果：`verify-29fi-execution-plan-2026-12-23.*`、`verify-fi-a-group-2026-12-23.*`、`verify-fi-linux-vm-2026-12-23.*`。

## 1. 关闭记录逐项 vs 证据（均存在、数字一致）

| 记录项（§1/§2） | 证据文件（存在/已入库） | 关键数字/结论（复核） |
|---|---|---|
| C+2 clean Win11 正式 | `f04-windows-clean-vm-c2-2026-12-23.md`（Lead `3b0b94e2`）+ raw `f04-win-c2test.log`（verify 副本 `verify-f04-windows-clean-vm-c2-raw-2026-12-23.txt`） | full/Inno E2+LLVM 23.1.7、doctor 0/0、build/hello exit0、Inno 安装/卸载 exit0 零残留、离线；portable slim 预期 |
| Windows 持久重启 + 真实包升级/回滚 | `f04-windows-clean-vm-c2-persist-upgrade-2026-12-23.md`（Lead `807e1c08`）+ raw `f04-win-persist2.log`/`f04-win-upgrade.log`/`f04-win-doctor-userfile.log` | 重启 LastBoot 13:15:08/uptime 6.4min → E2/doctor 0/0/build hello/卸载零残留；fix-482(E)↔C+2(E2) A→B→A2 commit E→E2→E、doctor 0/0、build/hello、外部数据保留、卸载零残留（同版本 0.1.0，非版本号升级）；D16 观察（安装根额外文件→E-DOCTOR-MANIFEST；外部用户数据 0/0；非产品缺陷） |
| C+2 clean Linux VM | `verify-f04-candidate-c2-clean-vm-2026-12-23.{md,json}` + raw（verify `24cfcc93`） | **59 PASS/0 FAIL/2 NOTE**（Ubuntu 24.04.5、C+2 E2、离线；tar/deb、C+1→C+2→回滚 C+1、SBOM 双路径、零残留；run1 48/11 脚本 bug 留证；rpm/hello NOTE 由 WSL+Rocky/clean Win11/release 覆盖） |
| Fedora 43 clean VM | `verify-f04-fedora-clean-vm-2026-12-23.{md,json}` + raw（`491b951a`） | 28 PASS/0 FAIL（C 资产；离线；原生 rpm/tar；C 无 SBOM 限制） |
| RHEL/Rocky | `verify-f04-rocky-rhel-clean-vm-2026-12-23.{md,json}` + raw/diag/images（`c67acac3`） | **Rocky 10.3（RHEL 10 等效；glibc 2.39+）33 PASS/0 FAIL/1 NOTE**；**Rocky 9.9（RHEL 9；glibc 2.34）不支持**（lanc 需 GLIBC_2.39；LLVM libs 2.38/2.36；静态 ELF 双证；用户接受边界） |
| C+2 审计/P8 | `verify-f03-candidate-c2-full-audit-2026-12-23.*`、`verify-sbom-license-audit-be292d70-2026-12-23.*`、`verify-candidate-c2-{integrity,ci,release}-2026-12-23.json`、`verify-linux-host-audit-c2-be292d70-2026-12-23.json`、`verify-f04-windows-clean-sdk-*`、Lead clean-SDK/repair smoke 证据；P8 `dcc6f47f`/Lead `8a3d4a39` | release `51250121568` success；9 项归档；Strict/audit-packages 0；WSL rpm 23 PASS；clean-SDK inventory `-RequireAll28` PASS；repair smoke 56/0；E2 CI `51249876607` success（四 job；audit 1636/0/6/144/0）；EV p14 ok9/stale4/missing1/drift4；readiness c2 EVIDENCE 4/PARTIAL 21→（REL-07 更新后）22/MISSING 0/ENV 4/BLOCKED 1/DEFECT 0 |
| C 历史证据保留 | C clean VM 41P/12F；C 无 SBOM；C+1 缺陷候选（uuid.lib）；C/C+1 归档 | 保留为缺陷/历史证据；不回填；B5 不入 C+2 |

## 2. 限制项 vs 记录（逐项确认未夸大）

1. **物理/真机、物理 air-gap**：ENV_BLOCKED；未做；不宣称 —— 记录一致（无相关通过声明）。**FI 物理侧仍待用户签（不默认 waiver）**。
2. **arm64 clean VM**：未做（GHA arm test 仅有）—— 记录一致；**CI arm test ≠ clean arm VM**。
3. **Inno 内部**：未直接读（black-box 安装/卸载/安装树 + clean Win11/repair smoke）；限制保留 —— 一致；C+2 审计/P8 均按限制记录。
4. **硬断电/磁盘满**：F-02 余项；**本轮 verify FI-Linux VM 已做硬断电（安装中 QEMU 强杀）/磁盘满/只读/旧资产损坏等子集**（`verify-fi-linux-vm-2026-12-23.*`；结果如实，含缺口/未做项；Windows 侧仍待 Lead/用户）；**不把 Linux 子集写成 Windows 完成**；记录口径“未做”需在 FI 结果后由 Lead/independent 决定是否更新为“部分执行”；本复核不改 Lead 记录。
5. **clean Win11 同一 VM、无 checkpoint**：限制；非全新重装 —— 一致。
6. **RHEL/Rocky 9 不支持**：真实 glibc 2.34 不兼容（双证）；RHEL/Rocky 10+ 支持；用户接受并文档化 —— 一致；未开 C+3/旧 glibc 构建。
7. **C 历史无 SBOM / Inno 内部未读 / self-consistency**：保留；F-01 已 closed（元数据）；F-01 不受 Windows 打包缺陷影响 —— 一致。
8. **same-version 0.1.0 升级/回滚**：Lead 记录明确“非版本号升级”；版本号升级/回滚由 F-02 fixtures（0.1.0↔0.1.1）/Windows clean VM 负责；**FI-B02/B03 仍标 PARTIAL（版本夹具/Windows 注入待 Lead/用户）** —— 一致；不写成“版本升级已验”。
9. **D16 额外文件观察**：记录为非产品构建缺陷；F-02 smoke 安装根用户文件场景不据此判 doctor 通过；交 independent（IR-29）—— 一致；verify 不自行改判。

## 3. 结论（verify 复核意见；不代签）

- **证据存在性/一致性**：关闭记录 §2 所列证据均存在；关键数字与 verify/Lead 证据一致；限制项与记录一致；未发现“以 partial/VM/runner 冒充全过”或 C+2 release-ready 声明。
- **F-04**：按用户签核“带限制关闭”口径，**证据面支持**；**最终关闭/落库由 independent 最终复核 + Lead/用户签核**；本文件不写 F-04 全过/关闭已生效；**F-04 全过不成立**（限制保留）。
- **F-03**：**保持 OPEN**（F-02 余项/硬断电/磁盘满/arm64/Inno 完整、H3-overnight、29 FI（本轮部分执行；E01/E02 P0 待主线/H3；Windows/物理项待 Lead/用户/签核）、P0、IR-22 限制/F-06、签核）；不写全关。
- **FI/29 例**：计划 `verify-29fi-execution-plan-2026-12-23.*`；本轮执行 A 组 7/7 + Linux VM 子集 + Lead Windows 既有证据；**未执行/部分项逐项列明、不默认 waiver、P0 不 waiver**（E01/E02 主线；Windows 注入 Lead/用户；C03 抓包窗口；物理/arm64 ENV_BLOCKED/用户签）。
- **C+2**：冻结 E2；非 release-ready/未发布；C/C+1/C+2 归档不动；B5 不入；**不写 C+2 release-ready/F-04 全过/Gate-L/1.0/发布**。

## 4. 后补（Lead `c2ba40e0` / independent P9 `8c4550f3` / Lead 16:5x）

- **F-04 = CLOSED_WITH_LIMITATIONS**：用户签核 + **independent P9 `8c4550f3` 最终复核**（非全过；限制 7 项保留）；记录 §1.4 已由 Lead `c2ba40e0` 更新为“**Linux FI 子集已做（早期强杀/220MB 磁盘满/只读；含 FI-FIND-01/02 gaps；Windows/物理/安装后期仍限制/未做）**”；**F-03 保持 OPEN**（F-02 余项/FI-FIND-01/02/H3/29 FI/P0/IR-22/29/30）。
- **FI-FIND-01**：**阻断/P1-or-P0-candidate 待 independent（P10）定级**（不写“非 P0”轻放）；**FI-FIND-02**：**F-02**；**待修已登记（repair owner）**；修复交付后 verify clean VM 复测（FI-FIND-01 截断 payload 拒绝/恢复/无静默损坏；FI-FIND-02 ENOSPC 半装清理/安全卸载）。
- **IR-29/IR-30（P9 新）**：IR-29 [P2] D16/F-02 口径；IR-30 [P2] RHEL/Rocky 9/glibc 文档；本复核不代签/不重开；F-04 带限制关闭状态以 Lead/P9 为准。
- **verify 待命**：repair 到位复测；Linux 后期中断（可选/排期）；C03 抓包（排期）；Windows clean VM FI 批次（Lead/用户）；E01/E02 P0（主线/H3 22:00）；不改 C+2/归档；不默认 waiver；P0 不 waiver。
