# Windows round2 run1 **raw 复核**（不按通过归并）— verify；2026-12-24 07:5x（task-24）

> 触发：Lead 07:5x 转来 raw（`C:\ManVM\winfi-round2\winfi-round2-result.json` 86KB + `.log`；自动脚本 EXIT=0；夹具 6/6 SHA 匹配），要求**先复核异常、分类有效证据/脚本缺陷/真实产品问题**，**不得写通过/29/29/F-03/F-02 关闭**。本文件=只读 raw 复核；**29FI 仍 23/6/0/0；readiness 4/24/0/4/1/0；不归并通过**；B01 手工进行中另核。
> 证据：本文件 + `...-raw-review-2026-12-24.json`；raw 副本 `verify-winfi-round2-run1-raw.json`（86KB）+ `...-log.txt`；夹具目录 `Man大文件\winfi-round2-2026-12-24\`（run1 raw 亦存）；脚本修正 v2=`scripts/verify-winfi-round2.ps1`（PS parse OK；待重跑验证）。

## 1. 结论（先给分类）

- **有效证据（可保留，但需与限制/重跑一起看）**：B02（0.1.0→0.1.1 manifest/版本迁移）、B03（0.1.1→0.1.0 回退）、B04（静默强杀→半装→重装恢复）、D01（损坏/缺失旧资产失败安全 + 合法 C2 回滚 + C3 升级）、E03 入口损坏不可执行（A）、DLL 库存=0（static CRT，DLL 注入不适用）、缺 clang/缺 LLVM 的 version/doctor 检出（B/D）；**B02/B03/B04/D01 均 manifest=0.1.0/0.1.1 与 version/commit 变化可核**。
- **脚本缺陷（run1 未有效验证、需重跑）**：① uninstaller 异步未等待 → B03/B04 uninstall 快照假残留；② 该竞态连锁 → D01_install_C3 起 `unins=false`、D01/E03 uninstall `ran=false`（**不能据此判产品不创建卸载器**，v2 修正后重跑验证）；③ `Invoke-Cmd` 未设 `WorkingDirectory` → `lanc new hello` 建在脚本目录而非 `$w` → E03B `build=null`、E03C/C2/D/E/F `hello 已存在`（**E03 构建级注入未验证**）；④ E03A `-998` 为 helper 捕获的 "not a valid application" 异常（应视为有效"不可执行"证据，v2 保留 err）。
- **环境/限制**：`env.admin=true`（PS Direct/会话为**管理员令牌**；与 B01「非管理员/UAC」预期不符）→ **B01 需按手工非管理员实际另记**；本轮 B02/B03/B04/D01/E03 在 elevated token 下；`0.1.1` 夹具=同 E4 payload 仅版本号（verify-only）；B04 为静默强杀非断电/快照。
- **真实产品问题**：**在有效证据范围内未发现产品缺陷**。待重跑确认：uninstaller 创建/卸载残留（竞态假设 vs 产品）→ v2；B04 中断后半装（lanc 在、LLVM 缺、无 manifest/卸载器；重装恢复）属**已记录观察/限制**（非静默成功）；B01 待手工；E03 构建错误待重跑。
- **处理**：**不归并通过**；29FI 仍 **23/6/0/0**；B01/重跑 raw 回来后按实际归并；**不写 29/29**；F-03/F-02 不关；不发布；P0 不 waiver；L2。

## 2. 逐异常复核（raw 字段）

| # | Lead 指出的异常 | raw 事实 | 分类 | 处置 |
|---|---|---|---|---|
| 1 | `env.admin=true` | `whoami desktop-a0rk64t\man`；`admin=True`；OS Win11 26100 | **环境/限制** | 记录"elevated token"；B01 非管理员/无 UAC 由手工另测 + `-CollectB01`；不据本轮写 B01 通过 |
| 2 | B03/B04 uninstall exit0 但 prefix/unins/path 残留 | B03_uninstall：exit0；快照 prefix=True, lanc=False, manifest=False, **unins=True**, menu0/reg0, **path=[Man\bin]**；B04_uninstall 同；随后 B04_interrupted 快照 **path=0**（证明稍后已清） | **脚本缺陷**（uninstaller 子进程异步；快照过早） | v2：uninstall 后轮询 prefix/unins/menu/reg/path 至清（≤90s）再快照；重跑验证 |
| 3 | D01_install_C3 起 unins=false；D01/E03 uninstall ran=false | B04_reinstall（无并发卸载）→ unins=True；B04_uninstall（exit0，快照 unins=True）后紧接 D01_install_C3（rc0；manifest=True/menu3/reg1/path1 但 **unins=False**）；E03_install 同；D01/E03 uninstall ran=false；final prefix/lanc/manifest=True/unins=False | **脚本缺陷（连锁/竞态）**；**待重跑确认是否产品** | v2：每组前 Clean-Baseline+等待；重跑若仍 unins=False → 升级为真问题调查；当前不判产品缺陷 |
| 4 | E03B `build.new` exit0 只创建 hello（build=null）；E03C/D/E `hello 已存在` | E03B `new` rc0 输出"已创建 `hello/`"但 `$w\hello` 不存在 → build/check=null；E03C/C2/D/E/F 的 `$w` 均全新，仍 `new` rc1 "`hello` 已存在" → **`lanc new` 在脚本目录创建 `hello`**（`Invoke-Cmd` 无 WorkingDirectory） | **脚本缺陷** | v2：`Invoke-Cmd` 显式 WorkingDirectory；`Run-Build` 用 `$w`+`lanc build`（无文件参数）+ 记录 `projectDir`；`Clean-Baseline` 移走 fixtures 目录残留 `hello`（run1 遗留） |
| 5 | E03A entry -998 | `version/doctor`：`exit=-998`，`err=Exception ... "The specified executable is not a valid application for this OS platform."`；恢复后 rc0 | **有效证据**（入口损坏→不可执行；非静默） | 保留；v2 记为"不可执行异常"；不判失败（期望失败） |
| 6 | B02/B03/B04 manifest/version/doctor 变化 | 见 §3 | **有效证据** | 保留；待 B01/重跑补齐后按实际归并（不写 29/29） |
| 7 | E03B/E03D doctor exit1 | E03B：doctor rc1/2 errors：**D6 E-DOCTOR-CLANG 找不到 clang** + D16 manifest 不一致（clang 不见了/.bak 额外）；E03D：doctor rc1/4 errors：D4 LLVM/D5 LLD/D6 CLANG/D16；version：E03D `LLVM 未找到` | **有效证据**（检出+诊断）；构建级待重跑 | 保留；E03 仍 PARTIAL |

## 3. 有效证据摘录（raw）

- **B02 0.1.0→0.1.1**：C3 rc0 → manifest `0.1.0`；V11 rc0 → manifest **`0.1.1`**；version 均 E4 `9b504a93…`/LLVM 23.1.7；doctor 0/0；menu 3/reg 1/path 1（无重复）。→ 版本迁移成功（同 E4 payload；elevated token）。
- **B03 0.1.1→0.1.0**：C3 rc0 → manifest **`0.1.0`**；version E4；doctor 0/0；menu3/reg1/path1。→ 回退成功。
- **B04 中断**：killed `ManLang-Setup-C3-0.1.0-x64:264` + `.tmp:1784`；setupStillAlive=false；中断态：prefix=True, lanc=True, manifest=False, unins=False, **version rc0 但 "LLVM 未找到"**, doctor rc1/4 errors, menu0/reg0/path0 → **半装（lanc 在、LLVM 未完成、无 manifest/unins）；非静默成功**；重装 rc0 → manifest 0.1.0/E4/doctor0/menu3/reg1/path1 → **恢复有效**。
- **D01**：corrupt C2 `exit=1`（C3 完整：manifest 0.1.0/E4/doctor 0/0/menu3/reg1）；missing 资产不存在→无操作、C3 完整；合法 C2 rc0 → version **C2 `be292d70…`**/doctor 0/0/manifest 0.1.0；C3 rc0 → E4；→ **失败安全 + 合法回滚/升级有效**（unins/卸载未验=脚本连锁）。
- **E03**：entry 损坏→Start 异常"not a valid application"（不可执行）；DLL 0 个（static CRT）；缺 clang→version rc0、doctor rc1/2 errors（D6/D16）；缺 LLVM→version `LLVM 未找到`、doctor rc1/4 errors（D4/D5/D6/D16）；恢复 rc0。**构建级 B/C/C2/E/F 未验证**（脚本缺陷）。

## 4. 脚本修正（v2；PS parse OK；待重跑）

`scripts/verify-winfi-round2.ps1`（v2；schema `man-winfi-round2/v2`；已复制到夹具目录）：
1. `Invoke-Cmd` 增 `WorkingDirectory`；`Run-Build` 用独立 `$w` + `lanc new hello` + `lanc --check` + `lanc build`（无文件参数）+ 记录 `projectDir` + 清理 `$w`。
2. `Uninstall-Product`：run 后**轮询** prefix/unins/menu/reg/path ≤90s 至清，记 `waited_s`/`residual`；`Clean-Baseline` 清 leftover prefix + fixtures 目录残留 `hello`（并报告）。
3. 每组（B04/D01/E03）前 `Clean-Baseline`；E03 增 `E03_baseline_build`；`Snap.doctor` 增 `fails[]`（`[FAIL]` 行）；E03A 保留 Start 异常（期望"不可执行"）。
4. 记录 `limitations`：0.1.1 verify-only；admin token→B01 不由此验证；B04 静默强杀非断电；static CRT 无 DLL。
5. 运行：`run-winfi-round2.cmd`（约 5–6min；覆盖写 `winfi-round2-result.json`）；**先清 guest 遗留 `C:\Users\man\Desktop\WinFI-R2\hello`**（v2 会自动移走并记录）；B01 手工（非管理员）另跑 `-CollectB01`。
- 预期（重跑验收点）：install 后 `unins=True`；uninstall 后 prefix/unins/menu/reg/path 全清（wait）；E03 baseline build rc0；缺 clang/lld/lld-link/LLVM/ucrt/libvcruntime → build rc≠0 且错误可行动；E03A 不可执行；D01 各步同 run1 + 卸载正常。

## 5. 状态/边界

- **29FI 仍 23/6/0/0**（B01/B02/B03/B04/D01/E03 仍 PARTIAL）；**readiness 4/24/0/4/1/0 不变**；**不写 29/29**；F-03/F-02 **仍 OPEN**（不擅自关）；C+3 内部冻结/未发布；不发布；P0 不 waiver；L2。
- **待**：① B01 手工（非管理员双击/UAC + `-CollectB01` + 截图）；② v2 重跑 raw（清 uninstaller/E03 构建/清理证据）；③ verify 复核后归并 29FI/readiness（按实际；E03 仍 PARTIAL 或按覆盖）；④ C03 全协议 v2 结果（另文）；⑤ Lead 回填/independent 复核。
