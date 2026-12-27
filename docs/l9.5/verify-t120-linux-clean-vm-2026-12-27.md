# task-120 clean-VM 证据（Linux 先；当前树 1958cdb6；Ubuntu 24.04 clean VM / QEMU TCG / 离线 phase2）：**50 PASS / 0 FAIL / 1 NOTE（ENV）** — 2026-12-27 17:5x–18:1x

> 角色：verify-release（task-120；D361 默认方案——clean VM Linux 先）。**只写 verify-*/scripts/verify-***；未改实现/CI/教程；不代签、不关 IR、不发布、不宣称 Gate-L/1.0。**Gate-L NOT_PASSED；Gate-E/Gate-S 阻塞；1.0 未完成；P0 不 waiver；IR-83 OPEN；B10 非 B9。**
> 结论（限定）：**当前树 `1958cdb6`（B10-R2 代码状态；Linux musl full tar）在干净 Ubuntu 24.04 cloud VM（QEMU TCG；fresh overlay；phase1 在线 staging → phase2 `-nic none` 离线）中：安装/运行（`--version`/`doctor`/`--check`/`new`）/卸载/零残留/旧→新升级/新→旧回滚 全部通过（50 PASS / 0 FAIL / 1 NOTE-ENV）**。**VM/TCG，不是物理机；phase1 在线 staging（非 air-gap）；不是 Windows clean VM；不是 UEFI；不是发布/验收/门通过。** GAP-35 仍 OPEN；Windows clean VM 未启动（需用户 UAC/窗口，未擅启）。

## 1. 产物与身份（SHA-256）

| 项 | 值 |
|---|---|
| 构建 commit | `1958cdb6ff06cf4f24277ff0d578148f11df81f29b88cf8fbfa8d4764bed5ec8`（当前树；D363 docs；crates = B10-R2 `4c3b5cb6`；**B10-R3 `e0932e40`/R4/R5 在运行期间落地，未含入本产物**；B10 非 B9） |
| musl-static `lanc`（Linux x86_64） | sha256 `5c8e67753b0ee4ba42acf0e577de182baf20564f28566bf461bf2cf638863123`（Windows 本机 `cargo build --release --target x86_64-unknown-linux-musl -p lanc`（RUSTFLAGS `-C linker=rust-lld`；MAN_COMMIT=1958cdb6）） |
| **Linux full tar**（当前树） | `man-lang-0.1.0-linux-x86_64-full.tar.gz`，174,421,390 B，sha256 **`20b5cf9958cb1ce7d6891c27058a2a3d96f4cce8ada612d899bcab44d9934166`**；WSL 内用 C2 的 LLVM 23.1.7 工具 + `dist/linux/package-full.sh` 打包；SBOM 14 files（9762 B；sha256 `acf15c3e...`） |
| `install.sh`（当前树） | `dist/linux/install.sh`，sha256 **`062cb85bd8f70cc19ad05d3b08f25dfedec01ae1785b55cb77de25271d328470`**（D180 更新/回滚流程） |
| 回滚基线（旧包） | C+4 tar（`candidate-c4-7539ff37`），sha256 **`3482de6732c91f0a775ccf3ea3f80730b848088fc5fa9b8425435dade8936393`**（**历史 P0 候选，非 release-ready**；仅作“旧版本”回滚基线；**旧 install.sh 未使用**，统一用当前 install.sh 的 D180 流程） |
| VM 镜像 | `Man大文件\f04-cloud\noble-server-cloudimg-amd64.img`（Ubuntu 24.04 cloud image；fresh 12G overlay） |
| QEMU | `qemu-system-x86_64` 9.2.94；TCG `-accel tcg -cpu max -m 4096 -smp 2`；phase1 user-net（仅宿主 HTTP `10.0.2.2:8035` 取资产）→ phase2 `-nic none` |
| 运行 | 单次 clean-VM 流程两跑：**run1 49/1/1**（verify 脚本 B11 用裸 `lanc smoke.man`=默认 build/link → 缺 crt 失败；**测试脚本调用错误，非产品失败**）→ 修正 `--check` 后 **run2 50/0/1**；run1 日志保留（`Man大文件\t120-linux-clean-vm-run1-2026-12-27\`）。**未伪造、未删失败记录。** |

## 2. run2 结果（50 PASS / 0 FAIL / 1 NOTE）

- **A. 资产/暂存（4/4）**：tar/old-tar/install.sh sha256 与宿主一致；`expected.sha256` 全部 OK；sha256sum -c rc=0。
- **B. 当前树全新安装/运行/卸载（18 PASS + 1 NOTE）**：
  - `install.sh --prefix /opt/man-t120` exit0；`lanc --version` = **commit `1958cdb6` + LLVM 23.1.7 + host x86_64-unknown-linux-gnu**；`lanc doctor` exit0 且 **0 errors, 0 warnings**；`lib/man/manifest.json` commit=当前；`sbom.spdx.json` 存在（SPDX-2.3、LicenseRef-MITNC-1.0）；LICENSE 含 NO CLAUDE；`lanc --check smoke.man` exit0（只诊断不产出）；`lanc new hello` exit0 且生成 `.man`；卸载 exit0 且 `bin/lanc`/`lib/man` 移除、用户文件保留；二次卸载幂等 exit0。
  - **NOTE B12（ENV）**：`lanc --run smoke.man` rc=1 —— clean Ubuntu 缺 `crtbeginS.o`/`-lgcc` 等宿主链接前置（**与 C4 E03 同 ENV**）；非产品失败；`--check` 独立通过。不据此判产品失败。
- **C. 升级/回滚（D180；21/21）**：
  - 旧 C4 tar 装到 `/opt/man-t120-roll` → 版本 `7539ff37`、manifest 旧；**当前 install.sh 覆盖升级** → 日志 `update: previous version uninstalled and verified cleared before installing this version (D180)` → 版本 `1958cdb6`、manifest 当前、旧 commit 不再在、doctor 0/0、sbom MITNC；
  - **回滚**：旧 payload（当前 install.sh D180 流程）覆盖 → 版本 `7539ff37`、manifest 旧、doctor 0/0；
  - 卸载 → `bin/lanc`/`lib/man` 移除；prefix 内无残留（见 D）。
- **D. 残留/全局（7/7）**：无 `bin/lanc`、无 `lib/man`（两个 prefix）；无 `/usr/local/bin/lanc`、`/usr/bin/lanc`；无 `/etc/profile.d/man.sh`（未用 `--modify-path`）；`/opt/man-t120` 仅剩用户文件 `user-keep.txt`，`/opt/man-t120-roll` 仅空目录。
- **边界**：phase1 在线 staging（宿主 HTTP）；phase2 离线（`-nic none`）；VM/TCG 单机；非物理/air-gap；非 Windows clean VM；非 UEFI；未测 deb/rpm、Fedora/Rocky/Debian、故障注入自动回滚、可复现构建。

## 3. 对 GL-01 / GL-10 的贡献与仍缺

- **新增（有限）证据**：Linux clean VM（VM/TCG）当前树安装/运行/卸载/零残留/**旧→新升级 → 新→旧回滚**（D180 流程）；记录 build commit、tar/install SHA、版本串、manifest、SBOM、日志。
- **仍缺（不写成通过）**：**Windows clean VM**（安装/卸载/升级/回滚/离线；需用户 UAC/窗口；**本次未启动**）；`deb`/`rpm` 包（本轮仅 tar）；Fedora/Rocky/Debian clean VM；arm64；离线 air-gap；故障注入/自动回滚失败路径；可复现构建；真实物理机；**GAP-35 仍 OPEN**；GL-01/GL-10/Gate-L 均**未过**；不发布。
- **UEFI**：只记 ENV（无 EFI stub；EFI stub + QEMU-OVMF 为 task-122；非本任务）。

## 4. 过程与协作（诚实）

- **安静窗口/锁**：`ai-write.lock` 为目录（17:02 空目录、无 owner.txt）；启动前无 cargo/qemu/check 进程；本线写入 `owner.txt`（`parallel AI-2 verify-release task-120`）后运行，结束已移除；**未碰 B10/WIP/实现/CI/教程**；未全局杀进程（只停本脚本启动的 QEMU/http）；未抢全量门。
- **打包**：Windows 本机交叉构建 musl `lanc`；WSL Ubuntu 仅用于 `dist/linux/package-full.sh` 打包（借用 C2 LLVM 工具）；WSL 的 Rust toolchain 不完整（无 bin）→ 未在 WSL 构建；未用 WSL 冒充 clean VM。
- **B10 跟踪（非本任务证据）**：B10 非 B9；B10-R1 `d1ba3023` CI `52088269927` 4/4 success（回填）；R2 CI `52090083299`/`52090107261`；运行期间 B10 3/40→5/40（R3 A16/D10、R4 A13、R5 GAP-25 探针）；HEAD 已前进；本 VM 产物锁定 `1958cdb6`。

## 5. 证据与复现

- 报告：本文件；`docs/l9.5/verify-t120-linux-clean-vm-2026-12-27.json`（机器可读：commit/资产 SHA/结果/日志/边界/run1+run2）。
- 脚本：`scripts\verify-t120-linux-clean-vm.ps1`（QEMU/cloud-init/phase1→phase2）；`scripts\verify-t120-linux-clean-vm-stage.sh`；`scripts\verify-t120-linux-clean-vm-offline.sh`。
- 原始：`Man大文件\t120-linux-clean-vm-2026-12-27\`（phase1/phase2/run 日志、当前 tar、install.sh、旧 C4 tar、SHA256SUMS；run1 日志在 `...run1-2026-12-27\`）；打包目录 `\\wsl$\Ubuntu\tmp\t120-out\`、`C:\tmp\t120-assets`、`C:\tmp\t120-1958cdb6`。
- 复现：`powershell -NoProfile -ExecutionPolicy Bypass -File scripts\verify-t120-linux-clean-vm.ps1 -Commit 1958cdb6ff06cf4f24277ff0d578148f11df81f29b88cf8fbfa8d4764bed5ec8`（需 QEMU + noble 镜像 + `C:\tmp\t120-assets`；窗口约 9 分钟）。

## 6. 下一步（建议）

1. **Windows clean VM**：待用户 UAC/窗口后按同模式做（win11 vhdx/Hyper-V 或 QEMU；安装/升级/卸载/回滚/离线）；不擅启。
2. **包类型/发行版**：deb/rpm 构建与 clean VM 安装；Debian/Fedora/Rocky clean VM；离线 air-gap；故障注入自动回滚。
3. **当前树更新**：B10 继续推进后如需最新树证据，重新构建/重跑（本次 pin `1958cdb6`；B10 非 B9，不混入 B9 clean）。
4. **UEFI**：EFI stub + QEMU-OVMF（task-122）；物理机仍需用户。
5. **GAP-35**：仅在本 VM（tar）+ Windows clean VM/真实包证据齐后由 Lead/repair 评估；当前仍 OPEN。
