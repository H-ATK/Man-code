# E03-Linux 注入（入口/LLVM/ld.lld 缺件）— clean C+3 VM；verify；2026-12-24 07:4x（task-24）

> 触发：task-24（29FI 余 6 PARTIAL 中 E03：DLL/CRT/入口注入）；verify 先做 **Linux/C+3 可脚本化部分**（入口损坏、缺 clang、缺 ld.lld、缺 LLVM 目录）；Windows 入口/LLVM/lld/CRT 注入写入 `verify-winfi-round2-runbook-2026-12-24.md` + `scripts/verify-winfi-round2.ps1` 待窗口。**E03 仍 PARTIAL**（不冒充完成）；不写 29/29/全过/发布；P0 不 waiver；L2。
> 证据：本文件 + `verify-e03-linux-entry-llvm-2026-12-24.json` + `...-raw.txt` + `...-run.sh`；归档 `Man大文件\c03-2026-12-24\`（`e03-linux-run.log.txt`；SHA256SUMS）；C03 另文 `verify-c03-c3-capture-2026-12-24.*`。

## 1. 环境/布局

- clean Ubuntu 24.04.5（QEMU TCG；overlay fresh）；C+3/E4 tar `dc6e629c…` + 交付 install.sh `38645def…`；安装 rc0（`payload validation: 15 files`）。
- **安装布局**：包内容映射到 `<prefix>/lib/man/`（`--prefix /opt/man-c3`）：`bin/lanc` → 软链 `/opt/man-c3/lib/man/bin/lanc`；**LLVM 实际在 `/opt/man-c3/lib/man/lib/man/llvm`**（包内 `lib/man/llvm` 再套一层；`lib/man/llvm` 路径为空，首轮误注入因路径错无效→已弃；**权威=修正路径后的 E03-FIX run**）。
- **基线构建（无注入）**：`lanc new hello` rc0；`cd hello && lanc build` → **rc1**：`ld.lld: error: cannot open crtbeginS.o; unable to find library -lgcc/-lgcc_s`——**clean VM 缺系统启动对象/gcc 运行库**（既有 Linux clean VM hello 环境限制；非产品缺陷；不影响注入结论：缺件错误可辨识）。
- 每步注入后恢复；最终 `--uninstall` rc0、prefix 空（零残留）。

## 2. 结果（E03-Linux；逐项）

| 注入 | 实测 | 判定 |
|---|---|---|
| **A 入口损坏**：`lib/man/bin/lanc` 截断写 `BROKEN` | `bin/lanc --version` **rc127**：`/opt/man-c3/bin/lanc: line 1: BROKEN: command not found`；doctor rc127；恢复后 rc0 | **不可启动**（非静默错值；错误明确） |
| **B 缺 clang**（`llvm/bin/clang` 移走） | `--version` rc0（仍显示 E4+LLVM 23.1.7）；`doctor` **rc1 / 2 errors**（D4 llvm-as ok、D5 ld.lld ok；缺 clang 被诊断）；`lanc build` **rc1**：`错误：跑不了 clang：No such file or directory (os error 2) 构建失败` | **检出+可行动** |
| **C 缺 ld.lld**（`llvm/bin/ld.lld` 移走） | `lanc build` **rc1**：`clang: error: unable to execute command: posix_spawn failed: No such file or directory ... linker command failed` | **检出+可行动** |
| **D 缺 LLVM 目录**（`llvm` 移走） | `--version` rc0：`LLVM 未找到（doctor 的 D4 会说明怎么装）`；`doctor` **rc1 / 4 errors**（`[FAIL] D4 (E-DOCTOR-LLVM) 找不到 llvm-as` + 安装建议）；`lanc build` rc1：`跑不了 clang：No such file or directory` | **检出+可行动** |
| 恢复 | `RESTORED_RC=0`；uninstall rc0；零残留 | 恢复/清理正常 |

- **判定**：**E03-Linux 部分覆盖**——入口损坏→rc127 非静默失败；缺 clang/ld.lld/LLVM→doctor 错误/构建可行动错误；无半装/静默错值；**E03 仍 PARTIAL**（Windows DLL/CRT/入口待窗口；full 包 static CRT 无独立 DLL；Linux clean VM 基线 build 环境限制；不冒充 DLL/CRT 注入）。
- **限制**：VM/TCG；Linux 包无 Windows DLL/CRT 概念（musl 静态）；clean VM 缺 crtbeginS.o/-lgcc→基线 build 失败（环境）；单次；`lanc build` 无文件参数；不含 Windows 注入；不写 29/29/全过/发布；P0 不 waiver；L2。

## 3. 关联/窗口

- **29FI**：FI-E03 仍 **PARTIAL**（本证据 + E03-Linux；Windows 入口/LLVM/lld-link/CRT 库注入由 `scripts/verify-winfi-round2.ps1` 在 Win11 窗口执行后归并）；**29FI 23/6/0/0**；不写 29/29。
- **Windows round2 窗口**（B01 交互 UAC；B02/B03 0.1.1 夹具；B04 中断；D01 回滚失败；E03 Windows 注入）：夹具 `Man大文件\winfi-round2-2026-12-24\`（0.1.1 SHA `9856abc1…`；verify-only，不进 C+3/不发布）；runbook/脚本已备；**需 Lead/用户窗口**（约 3–6 分钟 + B01 手工）。
- **F-02/F-03**：见 `verify-f02-f03-remaining-2026-12-24.md`；F-02/F-03 仍 OPEN；不擅自关；C+3 内部冻结/未发布；D142 并行。
