# GL-05 QEMU 示例验证（UART / asm / Cap / 中断 / 异步 PIT/PIC / 嵌套中断 / ring3 驱动 + `lanc new`）— 2026-12-22

> 角色：并行 AI-1 `docs-delivery`（task-8/10/11/13/16，四/五/六/七/八期；门/锁空窗口实测）｜**状态：🟡 QEMU x86_64 目标机 8/8 通过（7 示例 + `lanc new` 流程）；GL-05 未关闭**。
> 八期最终一致（2026-12-22 19:0x）：**8/8 保留自六期（18:1x），八期未重跑**；33 片段逐例与教程 19/19 已验（见 `gl-05-fragments-*`）；F10 `mod` 已登记 GAP-33（22 L74；不影响 QEMU 示例）；QEMU CI Stage 1 仍未接（19:03）；IR-13 增量 307,605 待 P4/候选 C。
> 边界：**QEMU 目标机验证 ≠ 真机 / 干净 Windows VM / Linux 宿主 / arm64**；其余仍 ENV_BLOCKED（见 §6）。未跑 cargo/check.cmd/重建 `lanc`；用现有 `target/debug/lanc.exe` + `C:\Program Files\qemu\qemu-system-x86_64.exe`。
> 关联：`scripts/manual-qemu-verify.ps1`、`docs/manual/examples/qemu/`、`docs/manual/00-零基础教程.md` §9/§11、`docs/manual/14-可运行示例集.md`、`docs/l9.5/ci-qemu-examples-proposal-2026-12-22.md`、`docs/l9.5/gl-05-fragments-2026-12-22.md`、`docs/l9.5/parallel-docs-requests-2026-12-22.md` R-05。

## 0. 结论

- **8/8 PASS**（脚本 `scripts/manual-qemu-verify.ps1`，QEMU 9.2.94；`lanc` mtime 2026-12-22 13:12:11；未重建；`git_head=b526ddb1`）：
  - `uart` → `BLM`；`asm` → `BLASM`；`cap_mmio` → `BLBV`；
  - `interrupt` → `BLSOD`（软件 `int 0x80` + `#[interrupt(128)]` + 原子发布-获取/RMW）；
  - **`timer_irq` → `BLSACNRD`**（PIT 1000Hz/8259 PIC 异步 IRQ0 + irqsave 临界区 + 嵌套 irqsave + EOI）；
  - **`nested_irq` → `BLIOD`**（`int 0x80` ISR 内再 `int 0x81`，两层 f64/局部值保真）；
  - `user_uart` → `BLGUTPKUTPK`（ring3 UART 驱动 + **`#[naked]` 入口** + TSS I/O 位图 + 越权 `#GP` + 崩溃重启两轮）；
  - **`new_flow` → `BLM`**（`lanc new qdemo` → 用 `uart.man` 替换 `src/main.man` → `lanc build --freestanding` → `target/qdemo.elf` → QEMU）。
- 证据：`docs/l9.5/gl-05-qemu-verify-2026-12-22.json`（`git_head=b526ddb1`、`lanc` 路径/mtime、QEMU 路径/版本、逐例 build/boot/串口/存活/状态、`new_flow`、`summary={total:8, examples:7, passed:8, failed:0, blocked:0, new_flow:"PASS"}`、ENV_BLOCKED/不宣称清单）。
- 这补上了 GL-05 的 QEMU/asm/Cap/UART + `lanc new` 流程 + 中断（软件/异步 PIT-PIC/嵌套）+ ring3 驱动 + `#[naked]`（**仅 QEMU 目标机**）；**不等于** GL-05 达标/关闭：干净 Windows VM、Linux 宿主、真机、CI 全量等仍未做；顶层片段已按模板逐例 `--check`（33 片段：22 自包含 + 1 上下文 + 1 反例 + 9 非代码；0 失败；F9/F10 已修教程；见 `gl-05-fragments-2026-12-22.md`）。
- 教程 §11 预期输出已按实测修正为 **`BLM`**；桌面 HTML 已重建并校验（见 §5；**IR-13 增量**：四期 303,194 已关；五期 305,529、六期 306,698、七期 307,605 均为“新 md 对应 HTML”，增量待 independent/候选 C 复评，不自行关闭）。

## 1. 示例与结果（当次 2026-12-22 18:1x）

| 示例 | 文件 / 来源 | 模式 | 构建 | 启动 | 串口（实际） | 断言 | 结果 |
|---|---|---|---|---:|---:|---|---|---|
| UART（教程 §11） | `qemu/uart.man` | `--boot-image` | 0.4s 级 | 5s | `BLM` | exact | ✅ |
| 内联 asm（3 次 outb） | `qemu/asm.man` | `--freestanding` | 0.4s 级 | 5s | `BLASM` | exact | ✅ |
| Cap `<Mmio<u32>>` 生命周期 | `qemu/cap_mmio.man`（`tests/cap_qemu.rs` 同逻辑） | `--freestanding` | 0.4s 级 | 5s | `BLBV` | prefix + alive | ✅ |
| 软件中断共享状态 | `qemu/interrupt.man`（`tests/isr_shared.rs`） | `--freestanding` | 0.4s 级 | 6s | `BLSOD` | prefix + alive | ✅ |
| **PIT/PIC 异步中断** | `qemu/timer_irq.man`（`tests/isr_async.rs` `TIMER_KERNEL`） | `--freestanding` | 0.4s 级 | 6s | `BLSACNRD` | prefix + alive | ✅ |
| **嵌套中断** | `qemu/nested_irq.man`（`tests/isr_async.rs` `NESTED_KERNEL`） | `--freestanding` | 0.4s 级 | 6s | `BLIOD` | prefix + alive | ✅ |
| ring3 UART 驱动 + `#[naked]` | `qemu/user_uart.man`（`tests/fixtures/uart_driver.man`） | `--freestanding` | 0.4s 级 | 7s | `BLGUTPKUTPK` | prefix `BLG` + `UT`×2/`P`×2/`K`×2 + 首个 `UT` 在首个 `P` 前 + alive | ✅ |
| **`lanc new` 流程** | `lanc new qdemo` + `uart.man` 替换 `src/main.man` | `new` + `build --freestanding` | 0.58s | 5s | `BLM` | exact + alive | ✅ |

- 汇总：`total=8 passed=8 failed=0 blocked=0 new_flow=PASS`；脚本 exit 0；总耗时约 **55–60s**（boot 45s + build ~3s + new_flow/收尾）。
- 环境：`lanc = target\debug\lanc.exe`（mtime 13:12:11；未重建）；`qemu = C:\Program Files\qemu\qemu-system-x86_64.exe`（QEMU 9.2.94）；Windows 单机；无头 `-display none -no-reboot -serial file:...`；临时目录 `%TEMP%\man-manual-qemu-*`，运行后清理。
- 断言口径：`BL` = 32 位加载器引导前缀；其余字母/`UT`/`SOD`/`ACNRD`/`IOD` 等为内核/用户态代码写 COM1（0x3F8）的字节。`cap_mmio`/`interrupt`/`timer_irq`/`nested_irq`/`user_uart`/`new_flow` 要求 QEMU 未提前退出。
- 示例来源与边界（夹具为准）：
  - `interrupt.man` ← `tests/isr_shared.rs`；`timer_irq.man`/`nested_irq.man` ← `tests/isr_async.rs`；`user_uart.man` ← `tests/fixtures/uart_driver.man`（`#[naked] fn driver_main`）。
  - `timer_irq`：单核 PIT/PIC 定时器中断；`irq_save/restore` 是测试内核 `asm!` 模式，不是语言内置原语；**不是 SMP/弱序 litmus/真机**。
  - `nested_irq`：单核软件中断嵌套 + FPU/局部值保真；**不是 SMP/真机**。
  - 以上为**从测试夹具复制到教程示例的 QEMU 验证副本**（注释标来源）；不属于“从零写驱动”教学正文。

## 2. 自动验证脚本（`scripts/manual-qemu-verify.ps1`）

- 只读：临时目录构建；不写仓库源码；不跑 cargo/check.cmd/网络；用已构建 `lanc`（`-Lanc` 可指定）+ 自动查找 QEMU（PATH → `C:\Program Files\qemu` → `C:\Program Files (x86)\qemu`）。
- 读 `docs/manual/examples/qemu/examples.json`：`id/file/title/mode/expect/match/require_alive/boot_seconds/counts/order`；顶层 `new_flow`。
- 逐例：`lanc <--boot-image|--freestanding> -o <tmp>.elf <src>` → QEMU `boot_seconds` → 串口 → 断言（match + counts/order + alive）→ 记录；`new_flow`：临时目录 `lanc new` → 复制 base → `lanc build --freestanding` → `target/*.elf` → QEMU。
- 退出码：0 全过；1 失败（`-FailOnBlocked` 时环境阻塞也 1）；2 环境阻塞（无 lanc/QEMU）且写 `ENV_BLOCKED`（不静默通过）。`-Only <id>`、`-SkipNewFlow`、`-BootSeconds`、`-KeepTemp`。
- CI 跟进：Lead **原则批准**进 Windows CI/`check.ps1`（先观察/一轮绿后 blocking；owner 主线；本线不改 CI）；两阶段精确 diff/成本（≈55–60s）/回滚见 `ci-qemu-examples-proposal-2026-12-22.md` §10；当前 `check.ps1`/`ci.yml` 尚未接入（待主线）。
- 复现：
  ```powershell
  powershell -NoProfile -ExecutionPolicy Bypass -File scripts\manual-qemu-verify.ps1 -OutDir docs\l9.5 -Label gl-05-qemu-verify-2026-12-22
  # 单例 / 只跑示例
  powershell -NoProfile -ExecutionPolicy Bypass -File scripts\manual-qemu-verify.ps1 -Only timer_irq -BootSeconds 6
  powershell -NoProfile -ExecutionPolicy Bypass -File scripts\manual-qemu-verify.ps1 -SkipNewFlow
  ```

## 3. `lanc new` → QEMU 全流程（实测）

```powershell
lanc new qdemo                       # 生成 qdemo/{mans.toml,mans.lock,src/main.man}
# 用 qemu/uart.man 覆盖 qdemo/src/main.man
cd qdemo
lanc build --freestanding            # → target/qdemo.elf
qemu-system-x86_64 -kernel target/qdemo.elf -m 128 -serial file:serial.txt -display none -no-reboot
# 串口：BLM
```
- 说明：`lanc new` 默认生成宿主模板（`fn main() i64`）；QEMU 示例需替换 `src/main.man` 为 `#[entry]` freestanding 程序再用 `lanc build --freestanding`；`lanc run` 是“构建并执行产物”，不用于 `-kernel` 启动。
- 已在 `new_flow` 自动复跑（`BLM`，QEMU 存活）；**QEMU 目标机**，不是真机/干净 VM。

## 4. 覆盖 / 未覆盖（如实）

**已验证（QEMU x86_64 目标机）**
- freestanding x86_64 镜像由现有 `lanc` 产出并经 QEMU `-kernel` 启动（`--boot-image`/`--freestanding`）；
- COM1 输出：UART `M`、asm `ASM`；
- `Cap<Mmio<u32>>` 生命周期（读/写→derive→valid→revoke→子失效）；
- 中断：软件 `int 0x80`+原子共享；**PIT(1000Hz)/8259 PIC 异步 IRQ0** + irqsave 临界区（cli 期间计数不变→恢复增长）+ 嵌套 irqsave 保持 IF=0 + EOI；嵌套中断（`int 0x80`→`int 0x81`，f64/局部保真）；
- ring3 UART 驱动：TSS I/O 位图仅授权 0x3F8..0x3FF、越权 COM2 → `#GP`、内核杀并重启两轮、`#[naked]` 入口；
- `lanc new` → `lanc build --freestanding` → QEMU。

**未验证 / 仍 ENV_BLOCKED**
- **真机 x86_64/UEFI**（本机无外接板/串口设备；QEMU 不是真机）；
- **干净 Windows VM**、**Linux 宿主**（无 WSL/Docker/Linux VM；Linux 走 CI 第二批）、**arm64/RISC-V**（`cross-smoke.ps1` 另有目标机冒烟，非本文件范围）、Fedora/RHEL、离线、回滚/升级；
- 真机多核/SMP/弱序 litmus、真实中断控制器/定时器在真机上的行为、DMA/IOMMU/页表权限/`validate`/EFAULT（GAP-07 其余项）；
- 教程顶层片段：33 片段按模板逐例 `--check`（22 自包含 + 1 上下文模板 + 1 反例 + 9 非代码；0 失败；模板只补 panic/main/上下文；F9/F10 已修教程；见 `gl-05-fragments-2026-12-22.md`）；19 个完整 `fn main` 块 19/19；宿主 17 正例/9 负例 26/26；
- 未跑 cargo/check.cmd/重建 `lanc`；未从干净环境重新安装。

## 5. 教程/HTML 同步与 IR-13 增量标注

- 教程：§11.2 预期 `BLM` + 自动验证 8/8 + `lanc new` 流程；§11.3 Cap（`BLBV`）；§9.2 asm/`#[naked]`；§9.3 中断（软件 `BLSOD`、异步 `BLSACNRD`、嵌套 `BLIOD`；单核，非 SMP/真机）；§9.4 现状；§11.4 进阶示例（含 ring3 驱动 `BLGUTPKUTPK`）；§12 Cap 行。
- `14`：§14.3.1（7 示例 + `new_flow`；8/8）、§14.6/§14.7/§14.8；README。
- **桌面 HTML（IR-13 增量标注）**：`python docs\manual\build_html.py` → `C:\Users\20823\Desktop\Man语言-零基础教程.html`；七期 **2026-12-22 18:59:01、307,605 B、SHA256 `c32f8156…`**（对应 md 131,694 B@18:52:28；含 F9/F10 教程修正）。
  - **IR-13 历史**：四期 303,194 B/`fa3dd66f…` 已与独立重建一致、IR-13 **已关闭**；五期 305,529 B/`323069ea…`（`cf7d149e`，随六期覆盖）；六期 306,698 B/`10f743b9…`：independent P3（`594a34cd`）已核 MATCH（CLOSED_BY_REVIEW，不重开），**Lead 19:0x 口径仍列 306,698 增量待复评（以最新 independent/Lead 为准）**；七期 307,605 B/`c32f8156…` 为最新增量，待 independent/候选 C 复评；本线**不自行关闭/不宣称发布**。
- 顶层片段：`gl-05-fragments-2026-12-22.md`（清点 66 块/不变量 PASS；33 片段模板口径逐例 `--check`：22+1+1+9、0 失败；F9/F10 已修教程；`gl-05-fragments-check-2026-12-22.json`）。

## 6. 不宣称 / 边界

- **不宣称** GL-05 关闭、Gate-L 通过、1.0 完成/发布、“只读文档能写代码”达标；**不宣称** QEMU 结果等于真机/干净 VM/Linux；**不宣称** IR-13 增量已关闭/CI 已接。
- QEMU 验证仅覆盖上述 7 示例 + `lanc new` 流程与串口断言；不覆盖 GAP-07 的页表/映射/validate/DMA/IOMMU，不覆盖真机多核/SMP/中断控制器/性能。
- 未改核心/编译器/测试/CI/状态/共享/其他设计/independent/verify；仅 `docs/manual/**`、`docs/l9.5/gl-05-*`、`scripts/manual-*`、`docs/manual/examples/qemu/**`。

## 7. 复现与证据

```powershell
# 1) QEMU 7 示例 + lanc new 流程（写 JSON；不跑 cargo/check；约 55-60s）
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\manual-qemu-verify.ps1 -OutDir docs\l9.5 -Label gl-05-qemu-verify-2026-12-22
# 2) 教程完整块（19 个 fn main）只读校验
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\manual-tutorial-check.ps1 -JsonOut docs\l9.5\gl-05-tutorial-blocks-2026-12-22.json
# 3) 顶层片段清点/不变量 + 逐例（模板）
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\manual-fragments-check.ps1 -JsonOut docs\l9.5\gl-05-fragments-2026-12-22.json
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\manual-fragments-verify.ps1 -OutJson docs\l9.5\gl-05-fragments-check-2026-12-22.json
# 4) 宿主示例 26/26
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\manual-verify.ps1 -JsonOut docs\l9.5\gl-05-manual-verify-2026-12-22.json
# 5) 桌面 HTML
python docs\manual\build_html.py
```

- 证据：`gl-05-qemu-verify-2026-12-22.json`（机器可读）+ 本文件；`gl-05-fragments-2026-12-22.json/.md`；`gl-05-tutorial-blocks-*.json`；`gl-05-manual-verify-*.json`。
- 说明：`git_head`/`lanc` mtime/耗时以 JSON 为准；QEMU 版本随环境变化；未跑/未完成项保持 ENV_BLOCKED/未做，不写成通过。
