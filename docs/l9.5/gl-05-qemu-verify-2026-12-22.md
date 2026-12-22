# GL-05 QEMU 示例验证（UART / asm / Cap / 中断 / ring3 驱动 + `lanc new` 流程）— 2026-12-22

> 角色：并行 AI-1 `docs-delivery`（task-8/10，四/五期；门/锁空窗口实测）｜**状态：🟡 QEMU x86_64 目标机 6/6 通过（5 示例 + `lanc new` 流程）；GL-05 未关闭**。
> 边界：**QEMU 目标机验证 ≠ 真机 / 干净 Windows VM / Linux 宿主 / arm64**；其余仍 ENV_BLOCKED（见 §6）。未跑 cargo/check.cmd/重建 `lanc`；用现有 `target/debug/lanc.exe` + `C:\Program Files\qemu\qemu-system-x86_64.exe`。
> 关联：`scripts/manual-qemu-verify.ps1`、`docs/manual/examples/qemu/`、`docs/manual/00-零基础教程.md` §9/§11、`docs/manual/14-可运行示例集.md`、`docs/l9.5/ci-qemu-examples-proposal-2026-12-22.md`、`docs/l9.5/parallel-docs-requests-2026-12-22.md` R-05。

## 0. 结论

- **6/6 PASS**（脚本 `scripts/manual-qemu-verify.ps1`，QEMU 9.2.94；`lanc` mtime 2026-12-22 13:12:11；未重建）：
  - `uart` → `BLM`；`asm` → `BLASM`；`cap_mmio` → `BLBV`；
  - **`interrupt` → `BLSOD`**（软件 `int 0x80` + `#[interrupt(128)]` + 原子发布/获取 + RMW 计数）；
  - **`user_uart` → `BLGUTPKUTPK`**（ring3 用户态 UART 驱动 + TSS I/O 位图授权 + 越权 `#GP` + 崩溃重启两轮）；
  - **`new_flow` → `BLM`**（`lanc new qdemo` → 用 `uart.man` 替换 `src/main.man` → `lanc build --freestanding` → `target/qdemo.elf` → QEMU）。
- 证据：`docs/l9.5/gl-05-qemu-verify-2026-12-22.json`（`git_head=afbceb14`、`lanc` 路径/mtime、QEMU 路径/版本、逐例 build/boot/串口/存活/状态、`new_flow`、`summary`、ENV_BLOCKED/不宣称清单；`summary={total:6, examples:5, passed:6, failed:0, blocked:0, new_flow:"PASS"}`）。
- 这补上了 GL-05 的“QEMU/asm/Cap/UART 示例未自动验证”+“`lanc new`→QEMU 全流程”+“中断/驱动示例”三环（**仅 QEMU 目标机**）；**不等于** GL-05 达标/关闭：干净 Windows VM、Linux 宿主、真机、顶层片段逐例、CI 全量等仍未做。
- 教程 §11 预期输出已按实测修正为 **`BLM`**（`BL`=加载器，`M`=程序）；桌面 HTML 重建并校验（见 §5）。

## 1. 示例与结果（当次）

| 示例 | 文件 / 来源 | 模式 | 构建 | 启动 | 串口（实际） | 断言 | 结果 |
|---|---|---|---|---:|---:|---|---|---|
| UART（教程 §11） | `qemu/uart.man` | `--boot-image` | 0.39s | 5s | `BLM` | exact | ✅ |
| 内联 asm（3 次 outb） | `qemu/asm.man` | `--freestanding` | 0.41s | 5s | `BLASM` | exact | ✅ |
| Cap `<Mmio<u32>>` 生命周期 | `qemu/cap_mmio.man`（`tests/cap_qemu.rs` 同逻辑） | `--freestanding` | 0.36s | 5s | `BLBV` | prefix + alive | ✅ |
| 中断（`#[interrupt(128)]`） | `qemu/interrupt.man`（`tests/isr_shared.rs` 的 KERNEL 同逻辑） | `--freestanding` | 0.38s | 6s | `BLSOD` | prefix + alive | ✅ |
| ring3 UART 驱动 | `qemu/user_uart.man`（`tests/fixtures/uart_driver.man` 同逻辑） | `--freestanding` | 0.46s | 7s | `BLGUTPKUTPK` | prefix `BLG` + `UT`×2/`P`×2/`K`×2 + 首个 `UT` 在首个 `P` 前 + alive | ✅ |
| **`lanc new` 流程** | `lanc new qdemo` + `uart.man` 替换 `src/main.man` | `new` + `build --freestanding` | 0.54s | 5s | `BLM` | exact + alive | ✅ |

- 汇总：`total=6 passed=6 failed=0 blocked=0 new_flow=PASS`；`manual-qemu-verify.ps1` exit 0。
- 环境：`lanc = target\debug\lanc.exe`（mtime 2026-12-22 13:12:11；未重建）；`qemu = C:\Program Files\qemu\qemu-system-x86_64.exe`（QEMU emulator version 9.2.94 / v10.0.0-rc4）；Windows 单机；无头 `-display none -no-reboot -serial file:...`；临时目录 `%TEMP%\man-manual-qemu-*`，运行后清理。
- 断言口径：`BL` 是 32 位加载器引导前缀；其余字母是内核/用户态代码写 COM1（0x3F8）的字节。`cap_mmio`/`interrupt`/`user_uart` 额外要求 QEMU 未提前退出。
- 证据来源与边界：
  - `interrupt.man` 与 `crates/lanc/tests/isr_shared.rs` 的 KERNEL 同一逻辑（`#[unsafe(reason)]` + `#[interrupt(128)]` + 原子 `AtomicU64` 发布-获取/RMW）；**单核软件中断**，不是 SMP/弱序 litmus；测试夹具为准。
  - `user_uart.man` 与 `crates/lanc/tests/fixtures/uart_driver.man` 同一逻辑（GDT/TSS/I/O 位图/ring3/页表/`#GP`/重启）；**宿主测试夹具为准**。
  - 两者是**从夹具复制到教程示例的 QEMU 验证副本**（注释标来源）；不属于“从零写驱动”的教学正文，教程仅作进一步阅读入口。

## 2. 自动验证脚本（`scripts/manual-qemu-verify.ps1`）

- 只读：临时目录构建；不写仓库源码；不跑 cargo/check.cmd/网络；用已构建 `lanc`（`-Lanc` 可指定）+ 自动查找 QEMU（PATH → `C:\Program Files\qemu` → `C:\Program Files (x86)\qemu`）。
- 读 `docs/manual/examples/qemu/examples.json`：`id/file/title/mode/expect/match/require_alive/boot_seconds/counts/order`；顶层 `new_flow`（`name/base_example/expect/match/boot_seconds`）。
- 逐例：`lanc <--boot-image|--freestanding> -o <tmp>.elf <src>` → QEMU 启动 `boot_seconds` → 读串口 → 断言（match + counts/order + alive）→ 记录；`new_flow`：临时目录 `lanc new qdemo` → 复制 base 示例到 `src/main.man` → `lanc build --freestanding` → `target/qdemo.elf` → QEMU。
- 退出码：0 全部通过；1 构建/启动/断言失败（`-FailOnBlocked` 时环境阻塞也返回 1）；2 环境阻塞（无 lanc/QEMU）且写 `ENV_BLOCKED`（不静默通过）。`-SkipNewFlow` 可跳过 new_flow；`-Only <id>` 只跑一例。
- 复现：
  ```powershell
  powershell -NoProfile -ExecutionPolicy Bypass -File scripts\manual-qemu-verify.ps1 -OutDir docs\l9.5 -Label gl-05-qemu-verify-2026-12-22
  # 仅一例 / 只加新流程
  powershell -NoProfile -ExecutionPolicy Bypass -File scripts\manual-qemu-verify.ps1 -Only interrupt -BootSeconds 6
  ```
- CI 接入建议见 `docs/l9.5/ci-qemu-examples-proposal-2026-12-22.md`（**未改 CI/check.ps1**；QEMU 在 Windows CI job 已装；建议第二批/Lead 批准）。

## 3. `lanc new` → QEMU 全流程（实测）

```powershell
lanc new qdemo                       # 生成 qdemo/{mans.toml,mans.lock,src/main.man}
# 用 qemu/uart.man 覆盖 qdemo/src/main.man
cd qdemo
lanc build --freestanding            # → target/qdemo.elf（启动镜像；内核基址 0x200000）
qemu-system-x86_64 -kernel target/qdemo.elf -m 128 -serial file:serial.txt -display none -no-reboot
# 串口：BLM
```
- 说明：`lanc new` 默认生成宿主模板（`fn main() i64 { return 0 }`）；QEMU 示例需替换 `src/main.man` 为 `#[entry]` freestanding 程序再用 `lanc build --freestanding`。`lanc run` 是“构建并执行产物”（宿主/可直接执行目标），不用于 `-kernel` 启动；QEMU 需用 `-kernel`。
- 该流程已在 `manual-qemu-verify.ps1` 的 `new_flow` 中自动复跑（`new_flow=PASS`，`BLM`，QEMU 存活）；**QEMU 目标机，不是真机/干净 VM**。

## 4. 覆盖 / 未覆盖（如实）

**已验证（QEMU x86_64 目标机）**
- freestanding x86_64 镜像由现有 `lanc` 产出并经 QEMU `-kernel` 启动（`--boot-image` 与 `--freestanding` 两条路径）；
- COM1（0x3F8）端口输出：UART `M`、内联 asm `ASM`；
- `Cap<Mmio<u32>>` 生命周期（根读写→派生只读子→子读→`cap_valid`→撤销父→子失效）；
- 软件中断 `int 0x80` + `#[interrupt(128)]` + 原子发布-获取/RMW 计数（`BLSOD`）；
- ring3 用户态 UART 驱动：TSS I/O 位图仅授权 0x3F8..0x3FF、越权 COM2 → `#GP`、内核杀进程并重启两轮（`BLGUTPKUTPK`）；
- `lanc new` 项目 → `lanc build --freestanding` → QEMU 启动（`BLM`）。

**未验证 / 仍 ENV_BLOCKED**
- **真机 x86_64/UEFI**（本机无外接开发板/串口设备；QEMU 不是真机）；
- **干净 Windows VM**、**Linux 宿主**（本机无 WSL/Docker/Linux VM；Linux 走 CI 第二批）、**arm64/RISC-V**（`cross-smoke.ps1` 另有目标机冒烟，非本文件范围）、Fedora/RHEL、离线、回滚/升级；
- 真机多核/SMP/弱序 litmus、真实中断控制器/定时器（PIT/PIC 由 `tests/isr_async.rs` 另有 QEMU 测试，未收为教程示例）、DMA/IOMMU/页表权限/`validate`/EFAULT（GAP-07 其余项）；
- 教程其余片段逐块（19 个完整 `fn main` 块仅 `--check`，见 `gl-05-tutorial-blocks-2026-12-22.json`）；宿主 17 正例/9 负例（26/26）另证；
- 未跑 cargo/check.cmd/重建 `lanc`；未从干净环境重新安装。

## 5. 教程/HTML 同步（IR-13 保持修复）

- `docs/manual/00-零基础教程.md`：§11.2 预期 `BLM` + 自动验证 + **`lanc new`→QEMU 步骤**；§11.3 已实测 Cap 生命周期（`BLBV`）；§9.2 指向 `asm.man`；§9.3 中断指向 `interrupt.man`（`BLSOD`，单核软件中断；非真机/SMP）；§9.4 现状（R34/R27–R29 已落；页表/映射/validate 仍 ⬜）；§11.4 指向 `user_uart.man`（ring3 驱动，非教学正文）；§12 Cap 行。
- `docs/manual/14-可运行示例集.md`：§14.3.1 QEMU 示例表（5 例 + new_flow/`lanc new` 流程）；§14.6/§14.7/§14.8 更新（QEMU 项已做；干净 VM/Linux/真机/顶层片段仍开放）；`docs/manual/README.md` 同步。
- **桌面 HTML 重建**：`python docs\manual\build_html.py` → `C:\Users\20823\Desktop\Man语言-零基础教程.html`；五期 **2026-12-22 18:06:10、305,529 B、SHA256 `323069ea…`**（对应 md 130,135 B@18:04:58；含 `BLSOD`/`BLGUTPKUTPK`/`lanc new` 等新内容；四期 17:26 版 303,194 B/`fa3dd66f…` 已与独立重建一致、IR-13 已关闭；每次教程改动后重建并记录，避免再次过期）。
- 注意：`build_html.py` 只构建教程 00 章（不含 14/15）；HTML 为本地桌面副本，不入库。

## 6. 不宣称 / 边界

- **不宣称** GL-05 关闭、Gate-L 通过、1.0 完成/发布、“只读文档能写代码”达标；**不宣称** QEMU 结果等于真机/干净 VM/Linux。
- QEMU 验证仅覆盖上述 5 示例 + `lanc new` 流程与串口断言；不覆盖 GAP-07 的页表/映射/validate/DMA/IOMMU，不覆盖真机多核/SMP/中断控制器/性能。
- 未改核心/编译器/测试/CI/状态/共享/其他设计；仅 `docs/manual/**`、`docs/l9.5/gl-05-*`、`scripts/manual-*`、`docs/manual/examples/qemu/**`。

## 7. 复现与证据

```powershell
# 1) QEMU 5 示例 + lanc new 流程（写 JSON；不跑 cargo/check；约 40s）
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\manual-qemu-verify.ps1 -OutDir docs\l9.5 -Label gl-05-qemu-verify-2026-12-22
# 2) 教程完整块（19 个 fn main）只读校验
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\manual-tutorial-check.ps1 -JsonOut docs\l9.5\gl-05-tutorial-blocks-2026-12-22.json
# 3) 宿主示例 26/26
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\manual-verify.ps1 -JsonOut docs\l9.5\gl-05-manual-verify-2026-12-22.json
# 4) 桌面 HTML
python docs\manual\build_html.py
```

- 证据文件：`docs/l9.5/gl-05-qemu-verify-2026-12-22.json`（机器可读）；本文件（中文说明）；教程/HTML 校验见 `docs/manual/README.md` 与提交说明。
- 说明：`git_head`/`lanc` mtime/耗时以 JSON 为准；QEMU 版本随环境变化；未跑/未完成项保持 ENV_BLOCKED/未做，不写成通过。
