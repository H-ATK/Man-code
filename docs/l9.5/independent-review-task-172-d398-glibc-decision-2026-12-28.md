# 独立评审 task-172：D398 glibc 证据包复核与用户决策建议（只读；不代签；2026-12-28 11:5x）

> 角色：独立评审 AI `independent-review`（task-172；L2 只读；只写 `docs/l9.5/independent-review-*`）。**不代签/不关闭 IR/P0/GL。不发布/L2/不预判 clean/v57；无付费（$0）**；不抢门；不改 D398/矩阵/README/18/代码/CI。用户 11:54 恢复“主线ai去跑主线了。能并行的直接开。”→ Lead D416 并行 task-170（Ubuntu strict air-gap/Debian）、task-171（GL-01 docs 同步）、task-172（本报告）。
> **快照**：HEAD `5f1dd125`（D416；task-171 docs 改动在工作树未提交）；**D398 仍待用户确认**；GL-01/GL-10 未关/未过；Gate-L NOT_PASSED；1.0 未完成；IR-83 OPEN；B13 40/40 收口、clean 0/40（非 B9）；B14 R1 未落（不写）；无付费。
> **一句话结论（不代签）**：**证据足以支持一个“精确写明的支持边界”，但不足以称“全发行版支持/clean/1.0”。建议优先让用户确认 Option A（接受边界）**：`lanc` 本体无 glibc；完整工具链 ≥2.38；Ubuntu 24.04 / Fedora 43 / Rocky 10.3 支持（带限定）；**Rocky 9.9/RHEL 9 整体不支持**（lanc/安装/rpm/回滚可用）；旧 glibc LLVM 作为**可选后置**，仅当用户明确要求 RHEL9/Rocky9 时再启动 spike；**不据此关闭 GL-01/GL-10/IR，不发布，不称 clean/Gate-L/1.0**。

## 1. 证据包核对（实测/读档）

| 证据 | 独立核对 | 结论/限定 |
|---|---|---|
| **lanc 本体** | readelf（task-160 `193cbc77`）：ELF **static-pie**；无 NEEDED/PT_INTERP/GLIBC；sha `635beb7c…`；Rocky 9.9 安装/version/rpm/回滚通过（52/10/3 中通过项） | **musl static-pie；无 glibc 动态依赖**；不得写 lanc 本体≥2.38/≥2.39（旧 IR-30/F-04 “lanc≥2.39” 已历史化；旧 F-04 文本仍含旧说法，勿引用为当前） |
| **完整工具链最低 glibc** | clang/ld.lld/llvm-as 直接 GLIBC ≤2.34；**捆绑 `libstdc++.so.6` 需 GLIBC_2.38+2.36；`libgcc_s.so.1` 需 2.35**；Rocky 9.9 日志 `GLIBC_2.38 not found (required by .../lib/libstdc++.so.6)` | **完整工具链 ≥2.38**（D398 仅对完整工具链成立） |
| **Ubuntu 24.04** | deb clean VM **32/0/2**（task-154）；doctor 0/0；`--check`；dpkg -r/残留；**phase1 宿主 HTTP staging→phase2 `-nic none`** | **deb 路径通过；非 strict air-gap；Ubuntu strict air-gap 待 task-170（进行中）** |
| **Fedora 43** | **strict air-gap 62/0/3**（task-154；两阶段 `-nic none`；vvfat 本地盘；cidata ISO）；rpm/tar/D180/残留 | **通过**；`--run` 属 ENV（host crt/gcc；同 Fedora/Rocky10/9.9 NOTE） |
| **Rocky 10.3（当前终稿 bundle）** | task-168 `092760f3` / D412：clean VM **strict air-gap 62/0/3**（phase1/2 `-nic none`；vvfat `/dev/vdb1`+`/dev/vdc1`；cidata ISO；SHA rc0）；bundle `a000dd5f`（代码 `5697b1ba`）；**LLVM 23.1.7 找到；doctor 0/0；`--check` PASS**；tar/rpm/D180 回滚/残留通过；日志摘要 `pass=62 fail=0 note=3` | **当前 bundle 通过（带限定）**：`--run` **ENV**（cloud image 缺 host crt/gcc；`cannot open crtendS.o/crtn.o`；非产品失败）；deb 未测（无 dpkg）；**glibc 具体版本未打印**（预期≥2.39，行为证据=LLVM/doctor 通过）；TCG/非物理；**不等于 end-to-end `--run` 已验证** |
| **Rocky 9.9** | **52 PASS/10 FAIL/3 NOTE**（task-154；glibc 2.34）；10 项失败全因 LLVM 23.1.7 需 GLIBC_2.38/2.36 → E-DOCTOR-LLVM；安装/rpm/回滚/残留通过 | **整体不通过**；lanc/安装/rpm/回滚可运行；**完整工具链不支持**；**不给 Rocky9 通过**；**RHEL 9 未单独测**（同 glibc 2.34 预期，不可写成 RHEL9 已验） |
| **旧 F-04（2026-12-23）** | Rocky 10.3 **33/0/1** 旧证据（旧资产/旧时点） | **保留、不删、不当当前已验**；当前 Rocky10 证据=task-168（62/0/3）；旧 F-04 文本旧“lanc≥2.39/glibc2.39+”需历史注 |
| **D412 声明** | 与 task-168 报告/JSON/phase2 日志一致；`--run` ENV/ deb 未测/旧 F-04 保留/GL-01 未关/D398 待用户 均已写 | **无过度声明**；三处措辞建议见 §3 |
| **D407/D410** | task-167 已核：终稿门 PASS 仅终稿证据、B13 clean 0/40 不追溯；R34/R36/R35 归因；无 clean/Gate-L/1.0 | **无过度声明**（0 clean 保留） |

- **证据完整性备注**：task-168 phase2 日志/摘要仍沿用“MAN T143 FEDORA CLEAN VM…”及“Fedora cloud image…”旧文案；报告/JSON 已如实说明；**实际是 Rocky 10.3 strict air-gap**（日志有 ROCKY OS/kernel、两阶段 `-nic none`、本地 vvfat、cidata ISO）；**不因文案否定证据，但引用时须注明**。
- **Ubuntu strict air-gap / Debian 12**：**未完成/待 task-170**；Debian 12 镜像仍 28KB 占位（ENV/USER）；Fedora/Rocky9/Rocky10 已 strict air-gap；**Ubuntu 仅 HTTP staging + phase2 离线**；arm64/物理/Windows clean VM/UAC 仍 ENV。**这些是边界/残余，不是“已通过”**。
- **文档同步**：task-171 已改 README/矩阵/18（工作树，未提交；D416 并行）；我读到 18 的旧段仍写“Rocky 10 当前 bundle 未复测”，新补充段已写 task-168 通过 → **需确保旧句标“已被 D412/task-168 取代”**；矩阵/README 已写 Rocky 10.3 当前 bundle（含 `--run` ENV/deb 未测）；以提交后为准；未提交前不宣称“文档已同步”。

## 2. 给用户的决策建议（不代签；供用户选择）

### 建议：**Option A（接受边界）作为当前 1.0 支持范围决定；Option B 作为可选后置（仅 RHEL9/Rocky9 为硬需求时）**

- **A 的精确内容（建议措辞）**：
  1. `lanc` 本体 **musl static-pie，无 glibc 动态依赖**（不得写 lanc≥2.38/2.39）；
  2. **完整工具链（捆绑 LLVM 23.1.7）最低 glibc ≥2.38**（libstdc++.so.6 2.38/2.36；libgcc_s 2.35）；
  3. **支持（当前终稿 bundle）**：**Ubuntu 24.04**（deb 32/0/2；Ubuntu strict air-gap 待 task-170）、**Fedora 43**（strict 62/0/3）、**Rocky 10.3**（strict 62/0/3；完整工具链/doctor/`--check`；`--run` ENV crt/gcc；deb 未测）；
  4. **不支持**：**Rocky 9.9 / RHEL 9（glibc 2.34）整体不通过**（仅 lanc/安装/rpm/回滚可运行；完整工具链不支持；RHEL 9 未单独测）；
  5. **残余/未验**：Debian 12（占位/ENV）、Ubuntu strict air-gap（task-170）、arm64、物理、Windows clean VM/UAC；旧 F-04 33/0/1 为历史；旧 glibc LLVM=可选后置；
  6. **范围声明**：仅支持边界，**不是 clean/Gate-L/1.0/发布/安全声明；不关 GL-01/GL-10/IR-83/P0；不是 P0 waiver**；GL-01/GL-10 仍按流程另行处理/登记残余。
- **A 的成本/风险/影响**：成本≈0 新构建/无付费；只需用户确认 + task-171 文档收尾 + task-170 证据；**收益**：不再被旧 glibc LLVM 阻塞，边界诚实、可复现、可审计；**风险/代价**：**排除 RHEL9/Rocky9 企业用户**；Rocky10.3 `--run` 未验（ENV）/deb 未测；Ubuntu strict air-gap/Debian12 未验；支持面窄于“全 Linux”。
- **B（旧 glibc LLVM 工具链）**：**仅在用户/目标用户明确需要 RHEL9/Rocky9 时启动**；先 **spike** 评估，不先承诺：
  - readelf 显示 clang/ld.lld/llvm-as 直接 GLIBC ≤2.34，问题集中在捆绑 libstdc++/libgcc（2.38/2.36/2.35）→ 理论上有两条路径：**(i) 用旧 glibc sysroot/Rocky9 工具链重建 LLVM 23.1.7 + 旧 libstdc++/libgcc；(ii) 静态/兼容打包 libstdc++/libgcc（需满足 LLVM 所需 GLIBCXX 符号，不能只换库）**；均非 drop-in；需验证 GLIBCXX 符号、构建可复现/SBOM、其他发行版不回归；
  - **成本/风险**：LLVM/clang+lld 体量大（clang ~282MB、ld.lld ~213MB）；构建/验证小时级至更久（不估付费；无付费）；维护旧工具链/安全补丁；失败风险；**影响**：推迟 GL-01/GL-10/1.0/GL-04c 等；**必要性**：仅取决于 RHEL9/Rocky9 是否硬需求。
- **不建议**：写“Rocky9/RHEL9 支持”“全发行版通过”“lanc≥2.38/2.39”“Rocky10 完全验证/`--run` 通过”“clean/Gate-L/1.0”；或把用户范围决定当作 GL-01/P0 关闭/waiver。
- **请用户决定的 4 件事**：①1.0 是否必须支持 RHEL9/Rocky9？（否→A；是→B spike）；②是否接受 Rocky10.3 `--run` ENV + deb 未测、Ubuntu strict air-gap/Debian12 待 task-170 为已记录限定？③是否接受上述精确支持矩阵措辞；④是否同意 A 后由 Lead 按流程记录 D398 决议（GL-01/GL-10 仍不自动关闭/不 clean）。

## 3. D407/D410/D412 过度声明核（0 正向；带限定）
- **D407/D410**：task-167 已核；B13 终稿门 PASS 仅终稿证据、clean 0/40 不追溯；R34/R36 att1、R35 att2、R9 P-18 候选；无 clean/Gate-L/1.0/安全；**无过度声明**。
- **D412**：数据与 task-168 一致；`--run` ENV/deb 未测/旧 F-04/GL-01 未关/D398 待用户 均明示；**无 clean/已关闭声明**；建议三处措辞收紧：①“完整工具链通过”→ **“LLVM 找到/doctor 0/0/`--check` 通过；`--run` ENV”**；②“Rocky 10.3 预期 ≥2.39”→ **未实测，勿当事实**（可补 `ldd --version`）；③“Rocky 9.9/RHEL 9”→ **RHEL 9 未单独测**（Rocky 9.9 为 glibc 2.34 实测边界）。
- **task-168 报告/JSON**：pass=62/fail=0/note=3 与日志一致；`--run` ENV/旧文案/glibc 未打印/TCG 均如实；**无过度声明**；旧 F-04 “33/0/1” 保留、不删。
- **0 正向过度声明**；残余见 §4。

## 4. 残余 / 风险（不改变 0 clean / 不关 IR）
- **O1（高；D398 待用户）**：用户尚未确认边界；**不代签**；GL-01/GL-10 未关；Gate-L NOT_PASSED；1.0 未完成；不预判 clean/v57。
- **O2（中；Rocky10 限定）**：`--run` ENV（host crt/gcc）；deb 未测；**glibc 版本未打印**（预期≥2.39 非实测）；TCG/非物理；**不要把 Rocky10 写成全功能/端到端已验**。
- **O3（中；Ubuntu/Debian）**：Ubuntu strict air-gap 未做（task-170 进行中）；Debian 12 占位/ENV；Ubuntu 的“通过”仅 deb + HTTP staging→phase2 离线；arm64/物理/Windows clean VM/UAC 未验。
- **O4（中；RHEL9/旧证据）**：RHEL 9 未单独测；旧 F-04 文本含旧“lanc≥2.39/2.39+”需历史注；旧 F-04 33/0/1 不当当前；旧 IR-30/README 已历史化；**勿引用旧文本作当前**。
- **O5（中；文档同步）**：task-171 docs 在工作树未提交（D416）；18 旧段“Rocky 10 未复测”与新补充并存→需标取代；提交后以新文档为准；当前不称“已同步”。
- **O6（中；范围/后续）**：接受 A 不等于 1.0/Gate-L/clean；GL-04a/GL-04c、GL-04c M1 task-147（未开始/3 spikes）、GL-11j→GAP-07/GL-04d→GL-04c M1、GL-05/06 0/2、GAP-03 2/GAP-07/GAP-25/FP 2/FP-STRUCT 1/FN-DIFF 3、IR-83 OPEN、D398、外部审计等仍在前；B14 不自动（用户/主线状态另行；task-172 不写 B14）。
- **O7（低；task-168 文案）**：phase2 摘要/`--run` NOTE 沿用 Fedora 旧文案（实际 Rocky10 strict）；报告已注；引用注明。
- **O8（低；环境）**：VM/TCG 单跑/非物理/非 Windows；无付费；不抢门。

## 5. 状态/限制
- **状态**：D398 待用户；GL-01 未关；GL-10 未过；Gate-L NOT_PASSED；1.0 未完成；IR-83 OPEN；B13 40/40 收口、clean 0/40；B14 不写；无付费；不代签/不关闭/不发布/P0 不 waiver/L2；不预判 clean/v57。
- **证据**：task-160 readelf；task-154 Ubuntu/Fedora/Rocky9；task-168 Rocky10 `092760f3` + JSON/log/SHA；D412；task-167（D407/D410）；task-171 docs 工作树（未提交）；旧 F-04；GL-01 矩阵/README/18。
- **限制**：只读复核/读档，未重跑 VM/readelf；Ubuntu strict air-gap/Debian 由 task-170 进行中；D398 待用户；不预判；不代签。
