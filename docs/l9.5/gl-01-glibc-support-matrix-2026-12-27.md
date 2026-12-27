# GL-01 Linux glibc 支持边界 / 支持矩阵（**D402 readelf 定论；D398 临时边界待用户确认**；2026-12-27；**GL-01 未关闭；GL-10 未过；Gate-L NOT_PASSED**）

> 角色：并行 AI-1 `docs-delivery`（**task-162**；docs-only；Lead D402；`[skip ci]`；无付费；不发布；不实现/不改代码/CI/门）。**按 task-160 `193cbc77` readelf/ELF 结论与 D402 修正 task-158 文档**（原 `bc2b3414`）；输入：verify **task-154 `93519bdf`**（D398 验收）+ independent **task-160 `193cbc77`**（readelf/ELF 核；WSL 当前 full-tree 资产；lanc sha `635beb7c…`）。**不改 task-154 数据/报告；不跑构建/readelf**。
> **性质**：**记录 D402 更正后的边界 + D398 临时边界（待用户确认；非 waiver）**；不是最终支持承诺、不是 1.0 发布支持声明；**不关闭 GL-01/GL-10/Gate-L**；不发布；不把 Rocky 9 写为通过；不把旧证据改写/删除（旧 IR-30/README “lanc≥2.39” 历史化/更正）。
> **结论先行（D402）**：**`lanc` 本体 = musl static-pie；readelf 无 NEEDED / 无 PT_INTERP / 无 GLIBC 版本需求 → 无 glibc 动态依赖；不得写“lanc 本体最低 glibc ≥2.38/≥2.39”**。**完整工具链最低 glibc ≥2.38**（clang/ld.lld/llvm-as 直接 GLIBC ≤2.34；捆绑 `libstdc++.so.6` 需 `GLIBC_2.38`+2.36、`libgcc_s.so.1` 需 2.35；Rocky 9.9 日志 `GLIBC_2.38 not found` 由 `libstdc++.so.6` 要求）。**Rocky 9.9：lanc/安装/rpm/回滚可运行；完整工具链（doctor/`--run`）不支持；整体不通过（52/10/3）**。**Ubuntu 24.04、Fedora 43 通过**；**Rocky 10 当前 bundle 未复测**（旧 F-04 33/0/1 旧证据保留、不删、不当当前已验）；Debian 12 镜像占位；不给 Rocky 9 通过；旧 glibc LLVM 独立工具链=后续可选/不现在做。**GL-01 未关闭；GL-10 未过；Gate-L NOT_PASSED；1.0 未完成；不发布。**

## 1. D402 readelf / ELF 定论（task-160 `193cbc77`；WSL 当前 full-tree；lanc sha `635beb7c…`；未改文件）

| 对象 | ELF 事实 | GLIBC 需求 |
|---|---|---|
| **`bin/lanc`**（sha `635beb7c…`；= task-143 musl lanc） | ELF 64-bit LSB **pie, static-pie linked**；`readelf -d` **无 NEEDED**；`readelf -l` **无 PT_INTERP**；`readelf -V` **无 GLIBC 版本需求** | **无 glibc 动态依赖（N/A；musl static-pie）**；可在 glibc 2.34 的 Rocky 9.9 安装/运行/`--version`/rpm/回滚（task-154 实测） |
| **`lib/man/llvm/bin/clang` / `ld.lld` / `llvm-as`** | 动态 ELF；NEEDED `libm`/`libz`/`libstdc++.so.6`/`libgcc_s.so.1`/`libc.so.6`/`ld-linux`；RUNPATH `$ORIGIN/../lib:…`；**直接** GLIBC 引用最高 **2.34** | 直接 ≤2.34；**但运行时加载捆绑库**（下） |
| **捆绑 `libstdc++.so.6`**（`lib/man/llvm/lib/`） | `readelf -V` 最高 **GLIBC_2.38**（含 2.36） | **要求 glibc ≥2.38**（Rocky 9.9 失败日志明确 `version 'GLIBC_2.38' not found (required by .../lib/libstdc++.so.6)`；2.36 亦缺） |
| **捆绑 `libgcc_s.so.1`** | 最高 **GLIBC_2.35** | 要求 ≥2.35 |
| **结论** | **lanc 本体无 glibc 要求；完整工具链（clang/lld/llvm-as + 捆绑 libstdc++/libgcc）有效最低 glibc = 2.38** | **D398 “≥2.38” 仅对完整工具链成立；不得写 “lanc 本体 ≥2.38/≥2.39”** |

- **范围/限制**：readelf 只核当前 full-tree 资产（sha `635beb7c…`）与捆绑 LLVM 23.1.7；**未做 ELF 全依赖闭包**（仅直接 + 捆绑 libstdc++/libgcc）；本线 task-162 **未重跑 readelf/未改代码/未重建**；task-160 结论为准。

## 2. D398 临时边界（待用户确认；非 waiver；按 D402 措辞更正）

| 项 | 边界（D398；待用户确认；D402 更正） | 证据/备注 |
|---|---|---|
| **`lanc` 本体** | **无 glibc 动态依赖**（musl static-pie；readelf：无 NEEDED/PT_INTERP/GLIBC） | **不得写 lanc 本体 ≥2.38/≥2.39**；可在 glibc 2.34 的 Rocky 9.9 安装/运行/`--version`/rpm/回滚（task-154 实测） |
| **完整工具链最低 glibc** | **≥2.38**（clang/ld.lld/llvm-as 直接 ≤2.34；捆绑 `libstdc++.so.6` 需 2.38+2.36；`libgcc_s.so.1` 需 2.35） | task-160 readelf；Rocky 9.9 日志 `GLIBC_2.38 not found` 由 `libstdc++.so.6` 要求；**D398 的 “≥2.38” 只对完整工具链成立** |
| **Rocky 9.9 / RHEL 9（glibc 2.34）** | **lanc/安装/rpm/回滚可运行；完整工具链（doctor/`--run`）不支持；整体不通过** | 52 PASS / 10 FAIL / 3 NOTE；10 项失败全因捆绑 LLVM 的 glibc 要求（E-DOCTOR-LLVM）；**非 lanc 代码缺陷**；**不给 Rocky 9 通过** |
| **Ubuntu 24.04（2.39）** | **通过** | clean VM deb：**32 PASS / 0 FAIL / 2 NOTE**（`dpkg -i`→doctor 0/0→`--check`→`dpkg -r`→残留） |
| **Fedora 43（2.42）** | **通过** | **strict air-gap** clean VM：**62 PASS / 0 FAIL / 3 NOTE**（两阶段 `-nic none`；vvfat 本地盘；cidata ISO） |
| **Rocky 10** | **当前 bundle 未复测**（D398 “未测” 的更正口径） | 旧 **F-04（2026-12-23）Rocky 10.3 clean VM 33/0/1 PASS**（`f04-closure-with-limitations-2026-12-23.md`；P9/P10 FI-B07；`c67acac3`）为**旧资产/旧时点证据**，保留不删、**不当当前 bundle 已验**；待用户/后续复测 |
| **Debian 12** | 镜像占位（ENV/USER） | deb 已在 Ubuntu 24.04（Debian 系）验；Debian 12-specific 未跑 |
| **旧 glibc LLVM 独立工具链** | **后续可选任务；不现在做** | 若用户需 Rocky 9/RHEL 9 完整工具链：旧 glibc 兼容 LLVM 构建/静态/自带 clang/单独工具链（D398 后置） |
| **旧 IR-30 / README “lanc 需 glibc ≥2.39”** | **对当前产物不成立 → 历史化/更正** | 当前 lanc = musl static-pie（无 glibc）；旧记录可能对应旧 glibc-linked 构建；**保留旧记录不删**；README 已按 D402 更正 |
| **GL-01 / GL-10 / Gate-L** | **未关闭/未过** | 本边界不改变门状态；不发布；无付费；**D398 待用户确认（非 waiver）** |

## 3. 支持矩阵（Linux；截至 task-154/D402；非发布支持声明）

| 发行版/环境 | glibc | lanc/安装/rpm/回滚 | 完整工具链（doctor/`--run`） | 整体 | 证据 |
|---|---|---|---|---|---|
| **Ubuntu 24.04.5 LTS**（clean VM） | 2.39 | ✅ | ✅（doctor 0/0） | **PASS — deb 32/0/2** | `verify-task-154-ubuntu-deb-clean-vm-2026-12-27.{md,json}` |
| **Fedora 43**（clean VM；strict air-gap） | 2.42 | ✅ | ✅ | **PASS — 62/0/3** | `verify-task-154-airgap-clean-vm-2026-12-27.{md,json}`；`verify-task-143-fedora-clean-vm-*` |
| **Rocky Linux 9.9**（clean VM；strict air-gap） | 2.34 | **✅ 可运行**（tar/rpm 安装/卸载/回滚/残留通过） | **❌ 不支持**（`E-DOCTOR-LLVM`；`--run` 失败） | **FAIL — 52 PASS / 10 FAIL / 3 NOTE（未通过）** | `verify-task-154-rocky9-airgap-clean-vm-2026-12-27.{md,json}` |
| Rocky 10 | — | 当前 bundle **未复测** | 未复测 | **未测（当前 bundle）**；旧 F-04 33/0/1 旧证据（旧资产/旧时点） | D402；旧 F-04/P9/P10（历史） |
| Debian 12 | — | ENV/USER（镜像占位） | ENV/USER | **未测** | task-154 NOTE |
| Ubuntu/Rocky air-gap | — | 仅 Fedora 43 strict air-gap；Ubuntu 为 HTTP staging（phase2 `-nic none`）；Rocky 9 为 strict air-gap | 同左 | 未做/未称通用 | task-154 delta |
| Windows clean VM / 物理 / arm64 | — | 不在本矩阵（未变） | — | 不称 clean/Gate-L/1.0 | 既有记录 |

## 4. Rocky 9.9 失败细节与归因（如实；D402 更正）

- **结果**：**52 PASS / 10 FAIL / 3 NOTE**。**通过**：A 资产 5/5；tar 安装/version commit/host target/`--check`/`new`/uninstall/用户文件/幂等；rpm 安装/卸载/用户文件/残留；D180 回滚链路（旧 C4→当前→回滚旧→卸载）；残留 5/5。**失败（10）**：B4/B5/B6、C4/C5/C6、D9/D10/D15/D16。
- **根因（非 lanc 代码缺陷）**：`DOC: [FAIL] D4 (E-DOCTOR-LLVM) 找不到 llvm-as`；失败日志明确 **`GLIBC_2.38 not found (required by .../lib/libstdc++.so.6)`**（2.36 亦缺）；`libgcc_s.so.1` 还需 2.35。**clang/ld.lld/llvm-as 直接 GLIBC 引用最高仅 2.34**——**不能写成“clang/lld 本体需 2.38”**；是**捆绑 libstdc++/libgcc 的 glibc 要求**导致完整工具链在 Rocky 9.9 不可用。`lanc --version` 显示 `LLVM 未找到`、doctor D4 `E-DOCTOR-LLVM`、`--run` 失败；**lanc/安装/rpm/回滚可运行**。
- **未做/不宣称**：不称 Rocky 9 clean/通过；不称 GL-01/GL-10/Gate-L/1.0 通过；不把 `--run` 的 NOTE 写成通过；未修复；未新开 IR/P0；旧 glibc LLVM 工具链未做（D398：后续可选）；未做 ELF 全依赖闭包。

## 5. 残余/待办（D402 后仍存；不隐藏）

1. **Rocky 10 当前 bundle 未复测**：旧 F-04（2026-12-23）Rocky 10.3 33/0/1 为旧资产/旧时点证据（保留不删、不当当前已验）；需当前 bundle 复测（用户/后续窗口）。
2. **Debian 12**：镜像 28KB 占位；deb 只在 Ubuntu 24.04 验；Debian 12-specific 仍 ENV/USER。
3. **air-gap**：仅 Fedora 43 严格达成；Ubuntu/Rocky air-gap 未做；vvfat FAT16 需拆分/换介质；不称通用。
4. **arm64/物理/Windows**：未变；不称 clean/Gate-L/1.0。
5. **ELF 范围**：readelf 只核当前 full-tree 资产 + 直接/捆绑 libstdc++/libgcc；未做全依赖闭包；未重建；task-162 未重跑 readelf。
6. **D398 临时边界待用户确认（非 waiver）**；旧 glibc LLVM 独立工具链=后续可选/不现在做。
7. **门/状态**：**GL-01 未关闭；GL-10 未过；Gate-L NOT_PASSED；1.0 未完成；不发布**；GAP-35 OPEN；无付费；未关 Gate；task-160/D402 复审结论已采纳。

## 6. 证据索引

- **readelf/ELF + D402**：`docs/l9.5/independent-review-task-160-b13r9-r20-task154-glibc-elf-2026-12-27.md`（§2.2 readelf：lanc musl static-pie；clang/lld direct ≤2.34；libstdc++ 2.38+2.36；libgcc 2.35）；`设计文档/19` §5.226 D402。
- `docs/l9.5/verify-task-154-ubuntu-deb-clean-vm-2026-12-27.{md,json}`（Ubuntu 24.04 deb 32/0/2）。
- `docs/l9.5/verify-task-154-airgap-clean-vm-2026-12-27.{md,json}`（Fedora 43 strict air-gap 62/0/3）。
- `docs/l9.5/verify-task-154-rocky9-airgap-clean-vm-2026-12-27.{md,json}`（Rocky 9.9 52/10/3；glibc 2.34；E-DOCTOR-LLVM）。
- `docs/l9.5/verify-task-154-gl-matrix-delta-2026-12-27.md`（GL-09/10/11d 增量；不重写全表）。
- 历史（不删）：`docs/l9.5/f04-closure-with-limitations-2026-12-23.md`（旧 Rocky 10.3 33/0/1；F-04 带限制）；`docs/l9.5/verify-task-143-fedora-clean-vm-2026-12-27.*`；`docs/l9.5/verify-task-120-linux-clean-vm-2026-12-27.*`。
- 决策：`设计文档/19` §5.222 D398（临时边界）+ §5.226 D402（readelf 修正）；`README.md` 平台支持边界（task-158→task-162 更正）；`设计文档/18` §10 历史注（task-158 + task-162 更正）。
- 本文件：`docs/l9.5/gl-01-glibc-support-matrix-2026-12-27.md`（task-158 建；task-162 按 D402 修正）。
