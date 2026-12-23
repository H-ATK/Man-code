# 候选 C+2 冻结记录（Lead，2026-12-23）

> **Lead 决定：冻结候选 C+2 = E2=`be292d70`（源/打包 F2b=`dee27428`，base C+1 E=`6881e9a3`）。** C+2 载体 = 归档 `Man大文件\candidate-c2-be292d70`；C/C+1 归档保留为缺陷证据（不返工、不回填）。**C+2 已冻结但未宣告 release-ready、未发布；F-03/F-04/F-02/H3/29 FI/P0 仍 OPEN；Gate-L NOT PASSED；1.0 未完成；无发布；P0 不 waiver；L2。**

## 身份/范围

- C+2：**E2=`be292d70`**（`be292d707f52b8bc54568d8424d517691de4a24ac1e49927df1992e77d01c250`）= C+1 E=`6881e9a3` + F2=`849fe8df`（repair 482：`dist/package.ps1` + `dist/windows/clean-sdk-link-smoke.ps1` + docs）+ **F2b=`dee27428`**（repair 483：`-RequireAll28`）+ E2 证据（gate/counts/manifest 3 文件）。
- 源/打包 **F2b=`dee27428`**（`dee27428c2d942bf12b9d0e796db7703c3a3d7cddf16ada5d47d97e7fc3b8d53`）；base C+1 E=`6881e9a3`；base C=`b1d569b8`。
- 范围：`git diff` E1→E2 **仅 6 文件**（package.ps1、clean-sdk-link-smoke.ps1、release-clean-sdk-link-smoke.md、candidate-c2-gate、evidence-counts、manifest）；**无 `crates/`、`Cargo.*`、`.github/workflows/ci.yml`、`scripts/check.ps1`、`dist/linux`、B5**；crates=C+1（independent 核）。
- 归档：C+2 `Man大文件\candidate-c2-be292d70`（9 项 + sums/prov/archive 证据；full `2bf9c95a…`/portable `a40e4a18…`/Inno `faef1cec…`/deb `a1bf8ec8…`/rpm `d57859f5…`/tar `b5d58f0d…`）；C+1 `candidate-c1-6881e9a3`、C `candidate-C-b1d569b8` 保留。
- release `51250121568` completed/success（linux-full + windows-full；head E2）；dev-latest 更新（非 C+2 载体；C+2 以归档为准）；provenance commit E2/sums_ok=true/is_signed=false/is_release=false。
- C+2 CI：F2 `51244156779` success、F2b `51247221910` success、**E2 `51249876607` success**（Lead/API 观察；verify 因匿名 API 限流待 13:46 后回填 check-runs/annotations）；C+2 本地门 attempt2 **1749/0/6**（attempt1 1 test flake `no_alloc_rejects_indirect_calls`；单跑过；IR-28 OPEN；未单列 QEMU 8/8）；manifest.commit=F2b；candidate=E2。
- C+2 clean Win11 正式复测 PASS（Lead；full/Inno build hello/run/doctor 0/0/安装卸载零残留/离线；`docs/l9.5/f04-windows-clean-vm-c2-2026-12-23.md`）；C+1 clean Linux VM 59/0/2 NOTE（verify `408cea7f`）；Fedora C 28/0；C clean VM 41P/12F（0 产品缺陷）；**C+2 clean Linux VM 未跑（F-04 余项；C+2 变更仅 Windows 打包+smoke）**。
- **verify C+2 复审 `33c65cbb`**：9 项/归档/Strict `-ExpectCommit be292d70` 0/audit-packages 0/WSL rpm 23 PASS/clean-SDK inventory `-RequireAll28`（um 454/libs 464/uuid 9/28/28）PASS/env 代理 hello PASS/repair smoke C+2 full+Inno 56 PASS（Inno 安装树 28/28）/clean Win11 证据复核 PASS；**EV p14 ok9/stale4/missing1/drift4；readiness c2 = EVIDENCE 4 / PARTIAL 21 / MISSING 1 / ENV 4 / BLOCKED 1 / DEFECT 0；release_gate_ready=false**；IR-26 支持关闭；IR-27 CI 接入为残余建议；Inno 内部未直接读限制。

## P8 结论（independent `dcc6f47f`；28 发现/关闭 14）

- **关闭 14**（P1 5：IR-05/07/15/20/**IR-26**；P2 9：IR-13/14/17/18/19/21/23/**IR-25**/**IR-27**）；**P0 0 关闭**；OPEN 6：IR-01/02/03（P0）、IR-06（F-04）、IR-24（H3-overnight）、**IR-28（gate flake）**；FIXED_AWAITING：IR-04/08/16/22；PARTIAL：IR-09/10/11/12。
- **IR-26/IR-27/IR-25 CLOSED_BY_REVIEW**；**F-01 保持 CLOSED_BY_REVIEW（元数据独立）**；IR-27 建议 CI/release 增跑 clean-sdk smoke（非阻断；后续增强，未在 C+2 冻结后改动 CI）；IR-28 观察/triage（不阻断 C+2 计数）。
- independent：C+2 修复/9 项/归档/Strict/provenance/clean-SDK/clean Win11 独立核一致；C+2 收口就绪但未宣告 release-ready/候选通过（冻结/采用由 Lead/用户）。

## Lead 决定（2026-12-23）

1. **C+2 冻结 E2=`be292d70`**（源 F2b=`dee27428`）；载体=归档；C/C+1 三档保留；B5 不入 C+2；C+2 不宣告 release-ready/发布。
2. **F-04 保持 OPEN（严格口径）**：不书面接受 ENV_BLOCKED/限制来关闭；余项：C+2 clean Linux VM（verify 进行中）、Windows 升级/回滚/持久 clean Windows/Inno 内部、RHEL/Rocky、arm64、物理/真机（ENV_BLOCKED）；C+2 已清除 C+1 的 Windows `uuid.lib` 阻塞；Fedora C 28/0、C+1 clean VM 59/0/2 NOTE 已补；**不写 F-04 全过/全关**。
3. **F-03 保持 OPEN**：C+2 EV/readiness 已生成（p14/4/21/1/4/1/0）；仍待 F-04 + F-02 余项 + H3-overnight + IR-22 限制/F-06 + independent/Lead 签核；**不写 F-03 全关**。
4. **F-01 保持 closed**（元数据；C 历史无 SBOM/Inno 内部/自洽限制保留）。
5. **C+2 EV/readiness 已由 verify `33c65cbb` 生成**（EV p14；readiness c2 = 4/21/1/4/1/0；`release_gate_ready=false`）；**C+1 clean VM 59/0 已提交 `408cea7f`**；**E2 CI 成功（`51249876607`；verify 待 13:46 限流解除后回填 check-runs/annotations）**；**C+2 clean Linux VM 未跑 → F-04 余项**（不写已跑）；C+2 仍非 release-ready。
6. **IR-28** 记录/观察（gate flake；根因未定；不阻断 C+2 计数）；**IR-27 CI 增强**（clean-sdk smoke 入 CI/release）列为后续建议，非 C+2 冻结后改动；**IR-22/F-06、IR-24 H3、IR-12/16、F-02 余项、29 FI（0/29）、P0/GAP-25/GL-11、1.0（NPU 32a/32b、真机 ENV_BLOCKED）、L2/L3、R-09/GAP-31** 仍待。
7. main manifest/candidate_c 对 C+2 的对齐由 Lead/verify 在后续状态提交处理；当前 mainline 仍 B5 线；C+2 冻结以 E2/归档为准。

## 禁止/红线

- 不写 C+2 release-ready/F-04 通过/F-03 关闭/Gate-L 通过/1.0 完成/已发布；
- C+1/C 不得静默改；C+2 E2 冻结后不再改；B5 不入 C+2；P0 不 waiver；L2；VM≠真机；Inno 内部未读；rpm WSL 非 clean；clean Win11 同一 VM/无 checkpoint；审计 self-consistency；C+2 不签名（is_signed=false）、非正式 release（is_release=false）。
