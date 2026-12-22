# GL-05 QEMU 示例验证（UART / 内联 asm / Cap MMIO）— 2026-12-22

> 角色：并行 AI-1 `docs-delivery`（task-8，四期；17:2x 恢复后门/锁空窗口实测）｜**状态：🟡 QEMU x86_64 目标机 3/3 通过；GL-05 未关闭**。
> 边界：**QEMU 目标机验证 ≠ 真机 / 干净 Windows VM / Linux 宿主 / arm64**；其余仍 ENV_BLOCKED（见 §5）。未跑 cargo/check.cmd/构建；用现有 `target/debug/lanc.exe` + `C:\Program Files\qemu\qemu-system-x86_64.exe`。
> 关联：`scripts/manual-qemu-verify.ps1`、`docs/manual/examples/qemu/`、`docs/manual/00-零基础教程.md` §11、`docs/manual/14-可运行示例集.md`、`docs/l9.5/parallel-docs-requests-2026-12-22.md` R-05。

## 0. 结论

- **3 个 QEMU 示例全部 PASS**（`uart` → `BLM`；`asm` → `BLASM`；`cap_mmio` → `BLBV`，且 QEMU 仍存活）：只读脚本 `scripts/manual-qemu-verify.ps1` 用现有 `lanc` 构建临时镜像、`qemu-system-x86_64` 无头启动、读 COM1 串口断言。
- 证据：`docs/l9.5/gl-05-qemu-verify-2026-12-22.json`（含 `git_head=d965d547`、`lanc` 路径/mtime、QEMU 路径/版本、逐例 build 耗时/串口/存活/状态、ENV_BLOCKED/不宣称清单）。
- 这补上了 GL-05 的“QEMU/asm/Cap/UART 示例未自动验证”一环（**仅 QEMU 目标机**）；**不等于** GL-05 达标/关闭：干净 Windows VM、Linux 宿主、真机、顶层片段逐例、CI 全量等仍未做。
- 教程 §11 的预期输出已按实测修正为 **`BLM`**（`BL`=引导加载器，`M`=教程程序；旧文只写 `M`）；桌面 HTML 已重建并校验含新内容（见 §4）。

## 1. 示例与结果（当次）

| 示例 | 文件 | 模式 | 构建 | 启动 | 串口（实际） | 断言 | 结果 |
|---|---|---|---|---:|---:|---|---|---|
| UART（教程 §11） | `docs/manual/examples/qemu/uart.man` | `--boot-image` | 0.61s | 5s | `BLM` | exact `BLM` | ✅ PASS |
| 内联 asm（3 次 outb） | `docs/manual/examples/qemu/asm.man` | `--freestanding` | 0.51s | 5s | `BLASM` | exact `BLASM` | ✅ PASS |
| Cap `<Mmio<u32>>` 生命周期 | `docs/manual/examples/qemu/cap_mmio.man` | `--freestanding` | 0.41s | 5s | `BLBV` | prefix `BLBV` + QEMU alive | ✅ PASS |

- 汇总：`total=3 passed=3 failed=0 blocked=0`；`scripts/manual-qemu-verify.ps1` exit 0。
- 运行环境：`lanc = target\debug\lanc.exe`（mtime 2026-12-22 13:12:11；B4-R2 构建；未重建）；`qemu = C:\Program Files\qemu\qemu-system-x86_64.exe`（QEMU emulator version 9.2.94 / v10.0.0-rc4）；Windows 单机；无头 `-display none -no-reboot -serial file:...`；每例独立临时镜像（`%TEMP%\man-manual-qemu-*`，运行后清理）。
- 断言口径：`BL` 是 32 位加载器先输出的引导前缀（`--boot-image`/`--freestanding` 镜像均含）；`M`/`ASM`/`BV` 是内核 `#[entry]` 自己写 COM1（0x3F8）的字节。`cap_mmio` 额外要求 QEMU 未提前退出（非三重故障）。
- 示例来源：`uart.man` = 教程 §11.1 原文（逐字节一致）；`asm.man` = 教程 §9.2 的 `asm!` 用法扩展为可观测 3 字符；`cap_mmio.man` = `crates/lanc/tests/cap_qemu.rs` 的 `KERNEL` 源码（同一 Cap 生命周期逻辑：`cap_from_mmio` → read/write → `cap_derive` → 子读 → `cap_valid` → `cap_revoke` → 子失效）。

## 2. 自动验证脚本（`scripts/manual-qemu-verify.ps1`）

- 只读：不写仓库源码（临时目录构建）；不跑 cargo/check.cmd/网络；用已构建 `lanc`（`-Lanc` 可指定）+ 自动查找 QEMU（PATH → `C:\Program Files\qemu` → `C:\Program Files (x86)\qemu`）。
- 读 `docs/manual/examples/qemu/examples.json`（`id/file/title/mode/expect/match/require_alive`）；逐例：`lanc <--boot-image|--freestanding> -o <tmp>.elf <src>` → QEMU 启动 `BootSeconds=5` → 读串口 → 断言 → 记录；写 `-OutDir/-Label` JSON。
- 退出码：0 全部通过；1 构建/启动/断言失败；2 环境阻塞（无 lanc/QEMU）并写 `ENV_BLOCKED`（不静默通过）。
- 复现：
  ```powershell
  powershell -NoProfile -ExecutionPolicy Bypass -File scripts\manual-qemu-verify.ps1 -OutDir docs\l9.5 -Label gl-05-qemu-verify-2026-12-22
  # 仅一例 / 更短启动
  powershell -NoProfile -ExecutionPolicy Bypass -File scripts\manual-qemu-verify.ps1 -Only uart -BootSeconds 6
  ```
- 不接入当前 `check.ps1`/CI（R-06 第一批为 `contract-all`/`manual-verify`/`manual-tutorial-check`）；若要进 CI 需 QEMU + 目标机窗口（Lead 决定/第二批）。

## 3. 覆盖 / 未覆盖（如实）

**已验证（QEMU x86_64 目标机）**
- freestanding x86_64 镜像可由现有 `lanc` 产出并经 QEMU `-kernel` 启动（`--boot-image` 与 `--freestanding` 两条路径都实测）；
- COM1（0x3F8）端口输出：教程 UART `M`；内联 `asm!` 的 `movw/movb/outb` 3 字符；
- `Cap<Mmio<u32>>` 生命周期状态机在裸机 x86_64 上运行：根能力读/写、派生只读子窗、子读、`cap_valid`、撤销父、子失效 → `BLBV`；
- 3 例均未触发 panic/三重故障（QEMU 存活）；构建 + 5s 启动总计约 1–2s 构建 + 15s 启动。

**未验证 / 仍 ENV_BLOCKED**
- **真机 x86_64/UEFI**（本机无外接开发板/串口设备；QEMU 不是真机）；
- **干净 Windows VM**、**Linux 宿主**（本机无 WSL/Docker/Linux VM；Linux 走 CI 第二批）、**arm64/RISC-V**（`cross-smoke.ps1` 另有 aarch64/riscv32/riscv64 目标机冒烟，非本文件范围）、Fedora/RHEL、离线、回滚/升级；
- 中断/定时器/IDT/页表/MMIO 映射/IOMMU/`validate`/EFAULT（GAP-07 其余项）；用户态 UART 驱动 + 端口能力 + 崩溃重启（另有 `tests/l5c3_driver.rs`/`uart_driver.man`，非教程示例）；
- 教程其余片段逐块（19 个完整 `fn main` 块仅 `--check`，见 `gl-05-tutorial-blocks-2026-12-22.json`）；`docs/manual/examples` 宿主 17 正例/9 负例（26/26）另证；
- 未跑 cargo/check.cmd/重建 lanc；未从干净环境重新安装。

## 4. 教程/HTML 同步（IR-13 桌面 HTML 过期）

- `docs/manual/00-零基础教程.md`：§11.2 预期改为 `BLM` 并注明 `BL`/`M` 来源；§11.2 增自动验证命令与证据链接；§11.3 改为**已实测**的 Cap 示例摘要（`cap_from_mmio`/`cap_mmio_read`/`cap_derive`/`cap_valid`/`cap_revoke` → `BLBV`）并链接 `examples/qemu/cap_mmio.man`，删除旧“撤销/派生 ⬜”表述；§9.2 链接 `asm.man`；§9.4 更新现状（R34/R27–R29 已落；页表/映射/validate 仍 ⬜；QEMU 示例已验）；§14.6/§14.7、`docs/manual/README.md`、`docs/manual/14` 同步。
- **桌面 HTML 重建**：`python docs\manual\build_html.py` → `C:\Users\20823\Desktop\Man语言-零基础教程.html`，**2026-12-22 17:26:28、303,194 B、SHA256 `fa3dd66fc568…`**（对应当前 md 128,466 B @17:25:23；与独立评审 IR-13 从 md 重建的 303,194 B/`fa3dd66f…` 一致；旧 292,608 B @13:16 已替换）；已核对 HTML 含 `BLM`/`BLASM`/`BLBV`/`manual-qemu-verify`/`cap_mmio.man` 等新文本 → **修复 IR-13“桌面 HTML 过期”**。
- 注意：`build_html.py` 只构建教程 00 章（不含 14/15）；HTML 为本地桌面副本，不入库。

## 5. 不宣称 / 边界

- **不宣称** GL-05 关闭、Gate-L 通过、1.0 完成/发布、“只读文档能写代码”达标；**不宣称** QEMU 结果等于真机/干净 VM/Linux。
- QEMU 验证仅覆盖上述 3 个示例与串口断言；不覆盖 GAP-07 的页表/映射/validate/DMA/IOMMU 等，不覆盖中断/驱动/用户态。
- 未改核心/编译器/测试/CI/状态/共享/其他设计；仅 `docs/manual/**`、`docs/l9.5/gl-05-*`、`scripts/manual-*`、`docs/manual/examples/qemu/**`（均本线范围）。

## 6. 复现与证据

```powershell
# 1) 跑 QEMU 示例（写 JSON；不跑 cargo/check）
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\manual-qemu-verify.ps1 -OutDir docs\l9.5 -Label gl-05-qemu-verify-2026-12-22
# 2) 教程完整块（19 个 fn main）只读校验
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\manual-tutorial-check.ps1 -JsonOut docs\l9.5\gl-05-tutorial-blocks-2026-12-22.json
# 3) 宿主示例 26/26
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\manual-verify.ps1 -JsonOut docs\l9.5\gl-05-manual-verify-2026-12-22.json
# 4) 桌面 HTML
python docs\manual\build_html.py
```

- 证据文件：`docs/l9.5/gl-05-qemu-verify-2026-12-22.json`（机器可读）；本文件（中文说明）；教程/HTML 校验记录见提交说明与 `docs/manual/README.md`。
- 说明：`git_head`/`lanc` mtime/耗时以 JSON 为准；QEMU 版本随环境变化；未跑/未完成项保持 ENV_BLOCKED/未做，不写成通过。
