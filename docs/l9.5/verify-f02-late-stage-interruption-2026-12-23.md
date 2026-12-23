# Linux 安装后期硬中断 + 恢复（C+2 tar + 交付 `install.sh` `38645def…`；clean VM；2026-12-23 18:4x）

> 角色：并行 AI-2 `verify-release`（task-14）。目的：29 FI/F-02 余项中的 **Linux 安装后期中断**（此前 F-04 限制：“硬断电/盘满 Linux 子集已做含 2 gaps；后期未做”）。本轮在 clean Ubuntu 24.04.5 VM（QEMU TCG；离线）用 **C+2 tar + 交付/已提交 `install.sh`（sha256 `38645def…`）** 执行：安装启动后 **按宿主 overlay 增长（≈569MB ≈ 复制后期）硬杀 QEMU**，重启检查半装/恢复。
> 边界：**不改 C+2/归档**；不写 F-04 全过/F-03 关闭/C+2 release-ready/29 全过；P0 不 waiver；L2；VM≠真机；**不是 C+3 交付复测**（C+3 资产待 release；本测用 C+2 tar + 同 hash 交付 installer，作为后期中断的安装器行为证据）。
> 证据：本文件 + `verify-f02-late-stage-interruption-2026-12-23.json` + raw `verify-f02-late-stage-interruption-2026-12-23-raw.txt`（late2 串口）；脚本 `verify-f02-late-stage-interruption-2026-12-23-run.py`。

## 1. 方法/口径

- **VM**：Ubuntu 24.04.5 cloud image（`noble-server-cloudimg-amd64.img`；607,831,552 B）；QEMU TCG `-cpu max -smp 2 -m 4G`；overlay 12G fresh；phase1 在线仅 staging（C+2 tar + `install.sh`），phase2/3 **`-nic none` 离线**；串口 root；`stty -echo` 保证输出可判；VM（非物理）。
- **安装器**：交付/提交版 `dist/linux/install.sh`（**sha256 `38645def84d79e5476d32696fb871fb8a3419ebc6a94e2e71ed9c2cd2fb382a1`**，`28cecbb6`；= verify 19/19 复测快照 = E3 `f989ef49` 同 hash）。
- **硬中断**：boot1 登录后后台启动 `install.sh --prefix /opt/man-late`；宿主监控 `overlay-late2.qcow2` 增长；**增长到 569MB（约 17.5s，≈复制后期）时 `Stop-Process -Force` 硬杀 QEMU**（非优雅关机）。
- **恢复/检查**：boot2 重启同 overlay；检查 `/opt/man-late`、`/tmp/inst.rc`、`/tmp/inst.log`；然后依次：plain `--uninstall`（对无 manifest/半装的态度）→ `--clean-partial` → 有效安装 → `--uninstall`；核对用户文件（`/opt/user-keep-late.txt`）与零残留。

## 2. 结果（late2 raw；时间线）

| 步骤 | 实测 |
|---|---|
| 安装启动 | 18:47:06；overlay0=773,062,656 B；后台 `install.sh --prefix /opt/man-late` |
| 硬中断 | **18:47:23；growth=569MB @17.5s → hard kill QEMU（Stop-Process -Force）**；kill loop growth=569MB |
| boot2 检查 | `---OPT/LIB/RC/LOG` 均为空；**STATE: `bin/lanc=NO lib/man=NO manifest=NO`**（未观察到半装/无 manifest 残留；`/tmp/inst.rc` 未生成） |
| plain `--uninstall` | **`PLAIN_RC=0`**；STATE `bin/lanc=NO lib/man=NO`；未拒绝/未报错（无安装/无半装可清）；无 "Refusing/partial" 提示出现 |
| `--clean-partial` | **`CLEAN_RC=0`**；STATE `bin/lanc=NO lib/man=NO`；`USERKEEP=keep-me`（`/opt/user-keep-late.txt` 保留） |
| 有效安装（C+2 tar + 交付 installer） | **`VI_RC=0`**；payload validation/post-install 输出存在（见 raw）；`lanc --version`/`doctor` 正常（见 raw） |
| `--uninstall` | **`UN_RC=0`**；STATE `bin/lanc=NO lib/man=NO`；`USERKEEP=keep-me`；零残留 |
| 恢复结论 | 本次后期硬杀后**未出现可见半装**（前缀无 bin/lib/manifest）；plain uninstall rc0（无操作/无可清）、`--clean-partial` rc0、有效安装/卸载 rc0、用户文件保留、零残留。 |

## 3. 判定（保守；F-02 后期中断）

- **后期硬中断（569MB/17.5s，复制后期）后：clean VM 重启未观察到半装；恢复路径 rc0（plain uninstall no-op、`--clean-partial`、有效安装、卸载、零残留、用户文件保留）**。与 C+2 B04「安装早期 ~2s 硬断电后 0 文件/无 manifest」一致；与 repair-485 `--clean-partial`/`--uninstall --force` 半装清理（ENOSPC 半装，D2–D5）互补。
- **限制（如实）**：①本次硬杀点（17.5s、overlay +569MB）后**未复现半装**——QEMU `Stop-Process` 硬杀可能丢失 guest 未回写页缓存/未提交 journal；**不能据此说“任何后期中断都自动无半装”**；半装清理由 ENOSPC 实测（D1–D5）+ repair fixtures 覆盖；②仅一次硬杀点；未覆盖升级/回滚中途硬杀（rollback 恢复树损坏负例仅 fixtures）；③VM/QEMU（非真机物理断电）；④C+2 tar + 交付 installer（安装器同 E3 hash；**不是 C+3 交付资产复测**；C+3 tar 待 release）；⑤不写 F-04 全过/F-03 关闭/C+2 release-ready/29 全过；P0 不 waiver；L2。

## 4. 关联/下一步

- 29 FI/F-02：Linux 安装后期中断（可选）→ 已有本轮证据（限定）；C+3 资产/clean VM/审计/P11 待 release 触发；Windows FI 批次 Lead/用户；E01/E02 已回填（E01 EXECUTED/E02 PARTIAL；H3 22:00）；H3 Lead 后台（verify 不启动）。
- 证据：raw `docs/l9.5/verify-f02-late-stage-interruption-2026-12-23-raw.txt`（late2-run.log）；overlay 已删（不入库）；C+2 归档未改。
