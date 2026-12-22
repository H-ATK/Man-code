# F-02 余项：C（`b1d569b8`）rpm 载荷本地核对（WSL Ubuntu 26.04；rpm 6.0.1；非 clean OS）——`rpm -qpl`/`%{LICENSE}`/`--root` 安装/载荷运行/doctor/卸载

> 角色：并行 AI-2 `verify-release`（task-14）。Lead 夜间授权：F-02 余项「rpm 本地未验」如可达则做（WSL 装 rpm 后 `rpm --root` 验证）；C 固定 `b1d569b8`/归档 `Man大文件\candidate-C-b1d569b8`；只读（不运行安装器/构建；不改 C/归档/CI/核心/dist）；**WSL 非 clean OS**（宿主 CPU/libc；非 clean VM/非物理机）；不写通过；不自行关 F-02。
> 证据：本文件 + `verify-f02-rpm-wsl-raw-2026-12-22.txt`（WSL 原始输出）；关联：`verify-f04-clean-vm-2026-12-22.*`（clean VM `rpm --root`；Ubuntu 24.04 `rpm2cpio` 限制）、`verify-sbom-license-audit-b1d569b8-2026-12-22.*`、`verify-f03-candidate-c-full-audit-2026-12-22.*`。

## 1. 环境与方法

- **WSL**：Ubuntu 26.04.1 LTS（WSL 2；非 clean OS；与宿主共享 CPU/内核）；`rpm` 6.0.1（Lead 授权在 WSL 安装 `rpm`+`cpio`；本轮仅用 `rpm`；`rpm2cpio`/`cpio` 未装）。
- **对象**：C 归档 rpm `Man大文件\candidate-C-b1d569b8\man-lang-0.1.0-1.x86_64.rpm`（129,310,021 B；sha256 `e4415cf1…`；复制到 ASCII 临时路径供 WSL 读；不改归档）。
- **方法**：`rpm -qpl`/`rpm -qp --qf '%{LICENSE}'`/`rpm -qpi`；`rpm --root /tmp/... --initdb` + `rpm --root -i --nodeps --nosignature --noscripts` → 直接运行 payload `lanc --version`/`doctor`、读载荷 LICENSE/manifest、查 sbom；`rpm --root -q`/`-e`；检查残留。**只读**（仅 WSL `/tmp` 临时 root；不改 repo/C/归档）。

## 2. 结果（C rpm；WSL；非 clean OS）

| 检查 | 结果 |
|---|---|
| `rpm -qpl` | 28 路径；含 `/usr/bin/lanc`、`/usr/lib/man-lang/{bin/lanc,LICENSE,README.md,man-env.sh,manifest.json,mans.lock,mans.toml,lib/man/llvm/bin/{clang,ld.lld,llvm-as,llvm-dwarfdump,llvm-objcopy},lib/man/llvm/lib/{libgcc_s.so.1,libstdc++.so.6,libz.so.1}}`、`/usr/share/man-lang/{LICENSE,mans.toml}`、`/usr/share/doc/man-lang/README.md`；**无 `sbom.spdx.json`**（C 冻结，符合 F-01 Linux 限制） |
| `rpm -qp --qf '%{LICENSE}'` | **`LicenseRef-MITNC-1.0`** |
| `rpm -qpi` | Name man-lang / Version 0.1.0 / Release 1 / Arch x86_64 / **Size 565,869,936** / Build Date 2026-12-22 21:32:41；**Unsigned** |
| `rpm --root --initdb` / `-i` | initdb rc=0；install rc=0（warning: private mounts in chroot not implemented — 非致命）；payload 落 `/tmp/.../usr/lib/man-lang/` 与 `/usr/bin/lanc` |
| payload `lanc --version` | **`lanc 0.1.0 (commit b1d569b8…)` + `LLVM 23.1.7`**（host x86_64-unknown-linux-gnu） |
| payload `lanc doctor` | **0 errors, 0 warnings** |
| payload LICENSE | `MIT + NO CLAUDE License (MITNC-1.0)`；`SPDX-License-Identifier: LicenseRef-MITNC-1.0` |
| payload manifest | `commit=b1d569b85451…`、`llvm=23.1.7`、`version=0.1.0`、`kind=portable-tar-full`、`files=14`、`has_sbom=false`；`sbom.spdx.json` 两路径均不存在（C 固定） |
| `rpm --root -q man-lang` | `man-lang-0.1.0-1.x86_64` |
| `rpm --root -e man-lang` | rc=0；`/usr/lib/man-lang` 与 `/usr/bin/lanc` 均清除（残留 0） |

## 3. 结论 / F-02 / F-01 口径

- **F-02 rpm 余项（本地）**：**rpm 载荷内容/运行已在本地核对**（WSL；非 clean OS）：`rpm --root` 安装/查询/卸载；payload `--version`=C+LLVM 23.1.7、doctor 0/0；LICENSE MITNC；manifest commit=C/llvm 23.1.7；**rpm 载荷无 SBOM（C 限制）**；`rpm -qpl`/`%{LICENSE}` 正常。
- **与 clean VM 的关系**：F-04 clean VM 已验 `rpm --root` 安装/查询/卸载；clean VM（Ubuntu 24.04）`rpm2cpio` 报 ">4GB cpio" 工具限制 → payload 解包组失败（非 rpm 包缺陷；见 `verify-f04-clean-vm` §4/§7）；**WSL rpm 6.0.1 的 `--root` 安装路径可正常读 payload** → 本轮补上 rpm 载荷直接运行/doctor/许可/manifest 核对（WSL 非 clean；clean VM 的 payload 直接运行仍受 rpm2cpio 工具限制，记为环境/工具项）。
- **F-01/IR-22**：C rpm 载荷**无 SBOM**（已本地读确认）；C 仍 F-01/IR-22 OPEN；**C+1**（repair 481；待 Lead 定）应含 rpm `sbom.spdx.json`（`/usr/lib/man-lang/` + `/usr/share/man-lang/`）；C+1 出后按 P5 §19（V-481-1/2/3）用同法（WSL `rpm --root` + `rpm -qpl`/`%{LICENSE}` + `audit-packages.py` tar/deb）复审；**不回填 C+1 到 C**。
- **F-02 整体**：rpm 本地 gap 已缩至「clean VM（非 WSL）payload 直接运行」环境项；硬断电/磁盘不足/离线/clean VM 等其余项见 F-04/repair 记录；**不自行关闭 F-02**（Lead/independent）。

## 4. 边界

WSL 非 clean OS（宿主 CPU/libc；非 clean VM/非物理机）；`rpm --root` 非真实系统安装；未使用管理员/UAC/提权（WSL root 仅客户机内；WSL rpm 安装经 Lead 授权）；只读 C 归档；不改 C/归档/CI/核心/dist；C+1 不含；不写通过；不宣告 Gate-L/Linux full/1.0/发布/真机/clean-VM 通过。
