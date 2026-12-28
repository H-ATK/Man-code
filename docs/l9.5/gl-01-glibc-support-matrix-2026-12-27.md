# GL-01 Linux glibc 支持边界 / 支持矩阵（**D402 readelf 定论；D398 临时边界待用户；D412/task-168 Rocky 10.3 当前 bundle 通过**；2026-12-28；**GL-01 未关闭；GL-10 未过；Gate-L NOT_PASSED**）

> 角色：并行 AI-1 `docs-delivery`（**task-171**；docs-only；`[skip ci]`；无付费；不抢 B14 门；不发布；不改代码/CI/门）。输入：**task-154 `93519bdf`**（Ubuntu/Fedora/Rocky 9.9；D398 验收）；**task-160 `193cbc77`**（readelf/ELF 定论；D402）；**task-168 `092760f3`**（**Rocky 10.3 当前终稿 bundle clean VM strict air-gap 62/0/3 PASS**；D412 验收）；task-171 同步 README/18。**未跑构建/readelf/VM；不改 task-154/168 报告**。
> **性质**：记录 **D402 readelf 定论 + D412 Rocky 10.3 当前 bundle 证据 + D398 临时边界（待用户确认；非 waiver）**；不是最终支持承诺/不是 1.0 发布支持声明；**不关闭 GL-01/GL-10/Gate-L**；不发布；**不称 clean**；不把 Rocky 9 写为通过；旧证据保留/历史化（旧 F-04 33/0/1 保留；旧 IR-30/README “lanc≥2.39” 历史化）。
> **结论先行（截至 task-168/D412）**：**`lanc` 本体 = musl static-pie；readelf 无 NEEDED/无 PT_INTERP/无 GLIBC → 无 glibc 动态依赖；不得写“lanc 本体最低 glibc ≥2.38/≥2.39”**。**完整工具链最低 glibc ≥2.38**（clang/ld.lld/llvm-as 直接 ≤2.34；捆绑 `libstdc++.so.6` 需 `GLIBC_2.38`+2.36、`libgcc_s.so.1` 需 2.35；Rocky 9.9 日志 `GLIBC_2.38 not found` 由 `libstdc++.so.6` 要求）。**Ubuntu 24.04 ✓**（clean VM deb **32/0/2**；**strict air-gap 待 verify task-170**）；**Fedora 43 ✓**（strict air-gap **62/0/3**）；**Rocky 10.3 ✓ 当前终稿 bundle**（clean VM strict air-gap **62/0/3**；**完整工具链通过**：LLVM 23.1.7 找到 / doctor 0/0 / `--check` PASS；tar/rpm/D180 回滚/残留通过；`--run` ENV host crt/gcc；deb 未测）；**Rocky 9.9 ✗**（**52/10/3**；**仅 lanc/安装/rpm/回滚可运行；完整工具链（doctor/`--run`）不支持；整体不通过**）；旧 F-04 Rocky 10.3 33/0/1 旧证据保留；Debian 12 镜像占位（Ubuntu strict air-gap/Debian 12 未定）；**D398 最低 glibc 边界仍待用户**；旧 glibc LLVM 独立工具链=后续可选/不现在做。**GL-01 未关闭；GL-10 未过；Gate-L NOT_PASSED；1.0 未完成；不发布；不称 clean。**

## 1. D402 readelf / ELF 定论（task-160 `193cbc77`；WSL 当前 full-tree；lanc sha `635beb7c…`）

| 对象 | ELF 事实 | GLIBC 需求 |
|---|---|---|
| **`bin/lanc`**（sha `635beb7c…`） | ELF 64-bit LSB **pie, static-pie linked**；`readelf -d` **无 NEEDED**；`readelf -l` **无 PT_INTERP**；`readelf -V` **无 GLIBC 版本需求** | **无 glibc 动态依赖（N/A；musl static-pie）**；可在 glibc 2.34 的 Rocky 9.9 安装/运行/`--version`/rpm/回滚（task-154 实测） |
| **clang / ld.lld / llvm-as** | 动态 ELF；NEEDED `libm`/`libz`/`libstdc++.so.6`/`libgcc_s.so.1`/`libc.so.6`/`ld-linux`；RUNPATH `$ORIGIN/../lib:…`；**直接** GLIBC 引用最高 **2.34** | 直接 ≤2.34；**但运行时加载捆绑库**（下） |
| **捆绑 `libstdc++.so.6`** | `readelf -V` 最高 **GLIBC_2.38**（含 2.36） | **要求 glibc ≥2.38**（Rocky 9.9 失败日志明确 `version 'GLIBC_2.38' not found (required by .../lib/libstdc++.so.6)`） |
| **捆绑 `libgcc_s.so.1`** | 最高 **GLIBC_2.35** | 要求 ≥2.35 |
| **结论** | **lanc 本体无 glibc 要求；完整工具链（clang/lld/llvm-as + 捆绑 libstdc++/libgcc）有效最低 glibc = 2.38** | **D398 “≥2.38” 仅对完整工具链成立；不得写 “lanc 本体 ≥2.38/≥2.39”** |

- 范围：readelf 只核当前 full-tree 资产（sha `635beb7c…`）与捆绑 LLVM 23.1.7；未做 ELF 全依赖闭包；task-162/171 未重跑 readelf。

## 2. 边界与 D398（待用户确认；非 waiver）

| 项 | 当前口径 | 证据/备注 |
|---|---|---|
| **`lanc` 本体** | **无 glibc 动态依赖**（musl static-pie） | 不得写 lanc 本体 ≥2.38/≥2.39；Rocky 9.9 上安装/运行/`--version`/rpm/回滚实测可运行 |
| **完整工具链最低 glibc** | **≥2.38** | clang/ld.lld/llvm-as 直接 ≤2.34；捆绑 libstdc++.so.6 2.38+2.36、libgcc_s.so.1 2.35 |
| **Ubuntu 24.04（2.39）** | **✓ 通过** | clean VM deb **32/0/2**（`dpkg -i`→doctor 0/0→`--check`→`dpkg -r`→残留）；**strict air-gap 待 verify task-170**（尚未做） |
| **Fedora 43（2.42）** | **✓ 通过** | strict air-gap clean VM **62/0/3**（task-154） |
| **Rocky 10.3（当前终稿 bundle `a000dd5f`；代码 `5697b1ba`）** | **✓ 通过（task-168；D412）** | clean VM strict air-gap **62/0/3**；**完整工具链通过**（LLVM 23.1.7 找到、doctor 0/0、`--check` PASS；无 GLIBC_2.38 缺符号）；tar/rpm/D180 回滚/sbom/卸载/残留通过；`--run` **ENV**（cloud image 缺 host crt/gcc；非产品失败）；deb 未测；**glibc 具体版本未打印（行为证据=LLVM/doctor 通过；预期 ≥2.39）** |
| **Rocky 9.9 / RHEL 9（glibc 2.34）** | **✗ 整体不通过（52/10/3）** | **仅 lanc/安装/rpm/回滚可运行；完整工具链（doctor/`--run`）不支持**；10 项失败全因 LLVM glibc 要求（E-DOCTOR-LLVM）；非 lanc 代码缺陷；不给 Rocky 9 通过 |
| **旧 F-04 Rocky 10.3 33/0/1** | **旧资产/旧时点证据；保留、不删、不当当前已验** | 当前 Rocky 10 证据=**task-168**（当前终稿 bundle 复测 62/0/3）；旧 F-04 记录仅历史 |
| **Debian 12** | 镜像占位（ENV/USER） | deb 只在 Ubuntu 24.04 验；Debian 12-specific 未跑；Ubuntu strict air-gap/Debian 12 未定（task-170 待） |
| **旧 IR-30 / README “lanc 需 glibc ≥2.39”** | **对当前产物不成立 → 历史化/更正** | 当前 lanc=musl static-pie；旧记录可能对应旧 glibc-linked 构建；保留旧记录不删 |
| **旧 glibc LLVM 独立工具链** | **后续可选任务；不现在做** | **D398 最低 glibc 边界/是否旧 glibc LLVM 仍待用户确认（非 waiver）** |
| **GL-01 / GL-10 / Gate-L** | **未关闭/未过** | 不发布；无付费；不称 clean；不代签 |

## 3. 支持矩阵（Linux；截至 task-168/D412；非发布支持声明）

| 发行版/环境 | glibc | lanc/安装/rpm/回滚 | 完整工具链（doctor/`--run`） | 整体 | 证据 |
|---|---|---|---|---|---|
| **Ubuntu 24.04.5 LTS**（clean VM） | 2.39 | ✓ | ✓（doctor 0/0） | **✓ deb 32/0/2**；strict air-gap **待 task-170** | `verify-task-154-ubuntu-deb-clean-vm-2026-12-27.*` |
| **Fedora 43**（clean VM；strict air-gap） | 2.42 | ✓ | ✓ | **✓ 62/0/3** | `verify-task-154-airgap-clean-vm-2026-12-27.*` |
| **Rocky Linux 10.3**（clean VM；strict air-gap；当前终稿 bundle） | 预期 ≥2.39（未打印） | ✓ | **✓**（LLVM 23.1.7/doctor 0/0/`--check`） | **✓ 62/0/3 PASS**（`--run` ENV host crt/gcc；deb 未测） | `verify-task-168-rocky10-clean-vm-2026-12-28.*` |
| **Rocky Linux 9.9**（clean VM；strict air-gap） | 2.34 | ✓ 可运行（tar/rpm/回滚/残留） | **✗ 不支持**（E-DOCTOR-LLVM；`--run` 失败） | **✗ 52 PASS/10 FAIL/3 NOTE** | `verify-task-154-rocky9-airgap-clean-vm-2026-12-27.*` |
| Debian 12 | — | ENV/USER | ENV/USER | 未测（镜像 28KB 占位） | task-154 NOTE |
| Windows clean VM / 物理 / arm64 | — | 不在本矩阵（未变） | — | 不称 clean/Gate-L/1.0 | 既有记录 |

- **air-gap**：Fedora 43 / Rocky 9.9 / **Rocky 10.3** 已 strict air-gap；**Ubuntu strict air-gap 待 verify task-170**（尚未做）；Debian 12 未定；不称通用。
- **旧 F-04 Rocky 10.3 33/0/1**：旧资产/旧时点证据保留；**当前 Rocky 10 证据=task-168（62/0/3）**。

## 4. Rocky 9.9 失败细节与 Rocky 10.3 对照（如实）

- **Rocky 9.9（52 PASS / 10 FAIL / 3 NOTE）**：通过：A 资产 5/5；tar 安装/version/host target/`--check`/`new`/uninstall/用户文件/幂等；rpm 安装/卸载/用户文件/残留；D180 回滚 19/19；残留 5/5。失败（10）：B4–B6、C4–C6、D9–D10、D15–D16。根因：`E-DOCTOR-LLVM`；日志 `GLIBC_2.38 not found (required by .../lib/libstdc++.so.6)`（2.36 亦缺）；`libgcc_s.so.1` 需 2.35；**clang/ld.lld/llvm-as 直接 GLIBC ≤2.34，不能写成“clang/lld 本体需 2.38”**；**lanc/安装/rpm/回滚可运行；完整工具链不支持；整体不通过**。
- **Rocky 10.3（当前终稿 bundle；62/0/3）**：**完整工具链 PASS**——LLVM 23.1.7 找到；doctor 0 errors 0 warnings（D4 llvm-as/D5 ld.lld/D6 clang 全 ok；**无 GLIBC_2.38 缺符号**）；`--check` PASS；tar/rpm/D180 回滚 19/19/sbom MITNC/卸载/残留 5/5；**`--run` NOTE/ENV**（cloud image 缺 host crt/gcc；非产品失败）；**deb 未测**（无 dpkg）；NOTE 文案沿用 Fedora 旧脚本（实际 strict：两阶段 `-nic none`、本地 vvfat、cidata ISO）。
- **不宣称**：不称 Rocky 9/10 clean 或通过门；不称 GL-01/GL-10/Gate-L/1.0 通过；不称安全；不称 deb/arm64/物理/Windows 已验；未修复；未新开 IR/P0。

## 5. 残余/待办（D412 后仍存；不隐藏）

1. **D398 最低 glibc 边界/是否旧 glibc LLVM：仍待用户确认（非 waiver）**；旧 glibc LLVM 独立工具链=后续可选/不现在做。
2. **Ubuntu strict air-gap 待 verify task-170**；**Debian 12** 镜像占位、未定；Ubuntu deb 已验（32/0/2），不等于 strict air-gap/Debian 12。
3. **Rocky 10.3**：`--run` ENV（host crt/gcc）；deb 未测；glibc 具体版本未打印（行为证据=LLVM/doctor 通过）；VM/TCG 单跑/非物理。
4. **Rocky 9.9**：整体不通过（仅 lanc/安装/rpm/回滚）；旧 glibc LLVM 工具链未做。
5. **arm64/物理/Windows**：未变；不称 clean/Gate-L/1.0。
6. **ELF 范围**：readelf 只核当前 full-tree 资产 + 直接/捆绑 libstdc++/libgcc；未做全依赖闭包；未重建；task-171 未重跑 readelf。
7. **门/状态**：**GL-01 未关闭；GL-10 未过；Gate-L NOT_PASSED；1.0 未完成；不发布；不称 clean**；GAP-35 OPEN；无付费；未关 Gate；task-168/D412 已采纳；task-170/172 进行中（不预判）。

## 6. 证据索引

- **D402 readelf/ELF**：`docs/l9.5/independent-review-task-160-b13r9-r20-task154-glibc-elf-2026-12-27.md`（§2.2）；`设计文档/19` §5.226 D402。
- **task-154（Ubuntu/Fedora/Rocky 9.9）**：`docs/l9.5/verify-task-154-ubuntu-deb-clean-vm-2026-12-27.{md,json}`；`verify-task-154-airgap-clean-vm-2026-12-27.{md,json}`；`verify-task-154-rocky9-airgap-clean-vm-2026-12-27.{md,json}`；`verify-task-154-gl-matrix-delta-2026-12-27.md`。
- **task-168（Rocky 10.3 当前 bundle）**：`docs/l9.5/verify-task-168-rocky10-clean-vm-2026-12-28.{md,json}`；`verify-task-168-gl-01-gl-10-matrix-delta-2026-12-28.md`；`设计文档/19` §5.236 D412。
- **历史（不删）**：`docs/l9.5/f04-closure-with-limitations-2026-12-23.md`（旧 F-04 Rocky 10.3 33/0/1；F-04 带限制）；`verify-task-143-fedora-clean-vm-2026-12-27.*`；`verify-task-120-linux-clean-vm-2026-12-27.*`。
- **决策/同步**：`设计文档/19` D398/D402/D412；`README.md` 平台支持边界（task-158→162→171）；`设计文档/18` §10 历史注（task-158/162/171）；`parallel-docs-requests`（task-158/162/171 记录）。
- 本文件：`docs/l9.5/gl-01-glibc-support-matrix-2026-12-27.md`（task-158 建；162/171 同步）。
